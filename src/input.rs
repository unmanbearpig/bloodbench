use crate::{Job, Mode, Options, Output, Search};
use std::{
    borrow::Cow,
    fs::File,
    io::{self, IsTerminal, Read, Write},
    path::Path,
};

fn read(path: &Path, zip: bool) -> io::Result<Vec<u8>> {
    if !zip && path != Path::new("-") {
        return std::fs::read(path);
    }
    let mut reader: Box<dyn Read> = if path == Path::new("-") {
        Box::new(io::stdin().lock())
    } else {
        let f = File::open(path)?;
        match path.extension().and_then(|s| s.to_str()).filter(|_| zip) {
            Some("gz" | "tgz") => Box::new(flate2::read::MultiGzDecoder::new(f)),
            Some("zstd" | "zst") => Box::new(zstd::stream::read::Decoder::new(f)?),
            Some("bz2") => Box::new(bzip2::read::MultiBzDecoder::new(f)),
            Some("xz") => Box::new(xz2::read::XzDecoder::new_multi_decoder(f)),
            Some("lz4") => Box::new(lz4_flex::frame::FrameDecoder::new(f)),
            _ => return std::fs::read(path),
        }
    };
    let mut data = vec![];
    reader.read_to_end(&mut data)?;
    Ok(data)
}
fn decode<'a>(input: &'a [u8], o: &Options) -> Cow<'a, [u8]> {
    use encoding_rs::*;
    let enc = o.encoding.as_deref().unwrap_or("auto");
    if enc == "none" {
        return Cow::Borrowed(input);
    }
    let codec = match enc {
        "utf-16le" => UTF_16LE,
        "utf-16be" => UTF_16BE,
        "latin1" => {
            return Cow::Owned(
                input
                    .iter()
                    .map(|&x| char::from(x))
                    .collect::<String>()
                    .into_bytes(),
            );
        }
        "windows-1252" => WINDOWS_1252,
        "utf8" | "utf-8" => UTF_8,
        _ => match Encoding::for_bom(input) {
            Some((codec, _)) => codec,
            None if enc == "utf-16" => UTF_16LE,
            None => return Cow::Borrowed(input),
        },
    };
    if codec == UTF_8 {
        return Cow::Borrowed(input.strip_prefix(b"\xef\xbb\xbf").unwrap_or(input));
    }
    Cow::Owned(
        codec
            .decode_with_bom_removal(input)
            .0
            .into_owned()
            .into_bytes(),
    )
}
pub(crate) fn process(
    s: &Search,
    job: &Job,
    filename: bool,
    index: &crate::cache::Index,
) -> Result<Output, String> {
    let o = &s.options;
    let path = &job.path;
    let mut shown = if path == Path::new("-") {
        b"<stdin>".to_vec()
    } else {
        path.as_os_str().as_encoded_bytes().to_vec()
    };
    if let Some(sep) = o.path_sep {
        for b in &mut shown {
            if *b == std::path::MAIN_SEPARATOR as u8 {
                *b = sep
            }
        }
    }
    if o.mode == Mode::Files {
        if job.explicit && !path.is_file() {
            return Err(format!("{}: not a file", path.display()));
        }
        shown.push(if o.null { 0 } else { 10 });
        return Ok(Output {
            matched: true,
            bytes: if o.quiet { vec![] } else { shown },
            ..Output::default()
        });
    }
    let (skip, id) = if job.explicit {
        (false, None)
    } else {
        index.probe(path)
    };
    if skip {
        return Ok(Output::default());
    }
    let raw = read(path, o.zip).map_err(|e| format!("{}: {e}", path.display()))?;
    let data = decode(&raw, o);
    if let Some(id) = id {
        index.learn(id, path, &data)
    }
    let binary = if o.text || o.null_data {
        None
    } else {
        memchr::memchr(0, &data)
    };
    if !job.explicit && !o.binary && binary.is_some_and(|x| x < 65536) {
        return Ok(Output::default());
    }
    let mut out = s.search(&shown, &data, filename, io::stdout().is_terminal())?;
    if let Some(pos) = binary
        && out.matched
        && !o.quiet
        && o.mode == Mode::Lines
    {
        let notice = if pos < 65536 || o.binary {
            Some(0)
        } else if o.mmap == Some(false) {
            Some(out.bytes.len())
        } else {
            memchr::memchr(0, &out.bytes)
                .map(|i| memchr::memrchr(b'\n', &out.bytes[..i]).map_or(0, |n| n + 1))
        };
        if let Some(cut) = notice {
            out.bytes.truncate(cut);
            if o.filename.unwrap_or(filename) {
                out.bytes.extend_from_slice(&shown);
                out.bytes.extend_from_slice(b": ")
            }
            writeln!(
                out.bytes,
                "binary file matches (found \"\\0\" byte around offset {pos})"
            )
            .unwrap()
        }
    }
    Ok(out)
}
