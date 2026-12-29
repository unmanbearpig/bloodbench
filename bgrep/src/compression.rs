#[derive(Debug, Clone, Copy, PartialEq)]
pub enum std_compress_gzip_Error {
    BadMagic,
    Corrupt,
    Truncated,
    ChecksumMismatch,
    OutputTooLarge,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum std_compress_zstd_Error {
    BadMagic,
    Corrupt,
    Truncated,
    ChecksumMismatch,
    OutputTooLarge,
    UnsupportedDict,
    DictMismatch,
    WindowTooLarge,
}
pub struct GzipOptions {
    pub max_out: usize,
}
pub struct std_compress_zstd_DecodeOptions {
    pub max_out: usize,
    pub max_window: usize,
}
pub fn std_compress_gzip_compress(s: &[u8]) -> Bytes {
    let mut v = vec![];
    flate2::read::GzEncoder::new(s, Default::default())
        .read_to_end(&mut v)
        .unwrap();
    v
}
pub fn std_compress_zstd_compress(s: &[u8]) -> Bytes {
    zstd::encode_all(s, 3).unwrap()
}
#[derive(Default)]
struct Feed {
    data: std::collections::VecDeque<u8>,
    eof: bool,
}
impl Read for Feed {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        if self.data.is_empty() && !self.eof {
            return Err(std::io::ErrorKind::WouldBlock.into());
        }
        self.data.read(b)
    }
}
impl std::io::BufRead for Feed {
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        if self.data.is_empty() && !self.eof {
            return Err(std::io::ErrorKind::WouldBlock.into());
        }
        self.data.fill_buf()
    }
    fn consume(&mut self, n: usize) {
        self.data.consume(n)
    }
}
use std::io::BufRead;
pub struct std_compress_gzip_Decoder {
    reader: flate2::bufread::GzDecoder<Feed>,
    limit: usize,
    total: usize,
    done: bool,
}
pub struct std_compress_zstd_Decoder {
    reader: zstd::stream::read::Decoder<'static, Feed>,
    limit: usize,
    total: usize,
    done: bool,
}
pub fn std_compress_gzip_Decoder_with_options(o: GzipOptions) -> std_compress_gzip_Decoder {
    std_compress_gzip_Decoder {
        reader: flate2::bufread::GzDecoder::new(Feed::default()),
        limit: o.max_out,
        total: 0,
        done: false,
    }
}
pub fn std_compress_zstd_Decoder_with_options(
    o: std_compress_zstd_DecodeOptions,
) -> std_compress_zstd_Decoder {
    let mut reader = zstd::stream::read::Decoder::with_buffer(Feed::default()).unwrap();
    reader.window_log_max(o.max_window.ilog2()).unwrap();
    std_compress_zstd_Decoder {
        reader,
        limit: o.max_out,
        total: 0,
        done: false,
    }
}
pub fn std_compress_zstd_Decoder_new() -> std_compress_zstd_Decoder {
    std_compress_zstd_Decoder_with_options(zstd_options(0))
}
macro_rules! decoder {
    ($ty:ident,$err:ident) => {
        impl $ty {
            pub fn staged_input(&self) -> usize {
                self.reader.get_ref().data.len()
            }
            pub fn is_finished(&self) -> bool {
                self.done
            }
            pub fn push_bounded(
                &mut self,
                d: &[u8],
                budget: usize,
                out: &mut Bytes,
            ) -> Result<(usize, usize), $err> {
                self.reader.get_mut().data.extend(d);
                let start = out.len();
                let mut block = [0; 16384];
                while out.len() - start < budget && !self.done {
                    let n = block
                        .len()
                        .min(budget - (out.len() - start))
                        .min((self.limit - self.total).saturating_add(1));
                    match self.reader.read(&mut block[..n]) {
                        Ok(0) => {
                            if !self.next_member() {
                                break;
                            }
                        }
                        Ok(k) => {
                            self.total += k;
                            if self.total > self.limit {
                                return Err($err::OutputTooLarge);
                            }
                            out.extend_from_slice(&block[..k])
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                        Err(e) => {
                            let s = e.to_string().to_ascii_lowercase();
                            return Err(
                                if e.kind() == std::io::ErrorKind::UnexpectedEof
                                    || s.contains("incomplete")
                                {
                                    $err::Truncated
                                } else if s.contains("checksum")
                                    || s.contains("corrupt gzip stream")
                                {
                                    $err::ChecksumMismatch
                                } else if s.contains("header") || s.contains("unknown frame") {
                                    $err::BadMagic
                                } else {
                                    $err::Corrupt
                                },
                            );
                        }
                    }
                }
                Ok((d.len(), out.len() - start))
            }
            pub fn finish_bounded(
                &mut self,
                budget: usize,
                out: &mut Bytes,
            ) -> Result<usize, $err> {
                self.reader.get_mut().eof = true;
                Ok(self.push_bounded(&[], budget, out)?.1)
            }
            pub fn finish(&mut self, out: &mut Bytes) -> Result<usize, $err> {
                self.finish_bounded(usize::MAX, out)
            }
        }
    };
}
decoder!(std_compress_gzip_Decoder, std_compress_gzip_Error);
decoder!(std_compress_zstd_Decoder, std_compress_zstd_Error);
pub fn std_compress_gzip_decompress(
    s: &[u8],
    max_out: usize,
) -> Result<Bytes, std_compress_gzip_Error> {
    let mut d = std_compress_gzip_Decoder_with_options(GzipOptions { max_out });
    let mut v = vec![];
    d.push_bounded(s, usize::MAX, &mut v)?;
    d.finish(&mut v)?;
    Ok(v)
}
pub fn std_compress_zstd_decompress(
    s: &[u8],
    max: usize,
) -> Result<Bytes, std_compress_zstd_Error> {
    let mut d = std_compress_zstd_Decoder_with_options(zstd_options(max));
    let mut v = vec![];
    d.push_bounded(s, usize::MAX, &mut v)?;
    d.finish(&mut v)?;
    Ok(v)
}
impl std_compress_gzip_Decoder {
    fn next_member(&mut self) -> bool {
        let feed = self.reader.get_mut();
        while feed.data.front() == Some(&0) {
            feed.data.pop_front();
        }
        if feed.data.is_empty() {
            self.done = feed.eof;
            return false;
        }
        let next = std::mem::take(feed);
        self.reader = flate2::bufread::GzDecoder::new(next);
        true
    }
}
impl std_compress_zstd_Decoder {
    fn next_member(&mut self) -> bool {
        self.done = true;
        false
    }
}
