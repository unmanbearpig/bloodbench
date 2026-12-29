// Ported from pkg/regex/ucd/ucd.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/ucd/ucd.blood:4
#[derive(Clone, Debug, PartialEq)]
pub struct Range {
    pub lo: usize,
    pub hi: usize,
    pub property: String,
}

// pkg/regex/ucd/ucd.blood:6
pub fn ucd_spaces(mut s: &[u8], mut start: usize, mut end: usize) -> usize {
    let mut at: usize = start;
    for i in start..end {
        if ((s)[i] != 32) && ((s)[i] != 9) && ((s)[i] != 13) {
            break;
        };
        at = (i + 1);
    }
    at
}

// pkg/regex/ucd/ucd.blood:15
pub fn ucd_point(mut s: &[u8], mut at: &mut usize, mut end: usize) -> Result<usize, Malformed> {
    Ok({
        let mut start: usize = (*at);
        let mut p: usize = 0;
        for i in start..end {
            let mut digit: u8 = std_num_digit_value((s)[i]);
            if (digit >= 16) {
                break;
            };
            p = ((p * 16) + (digit as usize));
            if (p > 1114111) {
                return Err(Malformed { at: i });
            };
            (*at) = (i + 1);
        }
        if ((*at) == start) {
            return Err(Malformed { at: (*at) });
        };
        p
    })
}

// pkg/regex/ucd/ucd.blood:32
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct Fold {
    pub plain: usize,
    pub folded: usize,
}

// pkg/regex/ucd/ucd.blood:37
pub fn folds(mut s: &[u8]) -> Result<Vec<Fold>, Malformed> {
    Ok({
        let mut folds: Vec<Fold> = Vec::<Fold>::new();
        let mut line: usize = 0;
        for _n in 0..s.len() {
            if (line >= s.len()) {
                break;
            };
            let mut end: usize = std_bytes_find_byte(&(s), line, s.len(), 10);
            let mut at: usize = ucd_spaces(s, line, end);
            line = (end + 1);
            if ((at == end) || ((s)[at] == 35)) {
                continue;
            };
            let mut plain: usize = (ucd_point(s, &mut (at), end))?;
            at = ucd_spaces(s, at, end);
            if ((at >= end) || ((s)[at] != 59)) {
                return Err(Malformed { at: at });
            };
            let mut status: usize = ucd_spaces(s, (at + 1), end);
            if (status >= end) {
                return Err(Malformed { at: status });
            };
            at = ucd_spaces(s, (status + 1), end);
            if ((at >= end) || ((s)[at] != 59)) {
                return Err(Malformed { at: at });
            };
            let mut st: u8 = (s)[status];
            if ((st == 70) || (st == 84)) {
                continue;
            };
            if (st != 67) && (st != 83) {
                return Err(Malformed { at: status });
            };
            at = ucd_spaces(s, (at + 1), end);
            if (at >= end) {
                return Err(Malformed { at: at });
            };
            let mut folded: usize = (ucd_point(s, &mut (at), end))?;
            at = ucd_spaces(s, at, end);
            if (at < end) && ((s)[at] == 59) {
                at = ucd_spaces(s, (at + 1), end);
            };
            if (at < end) && ((s)[at] != 35) {
                return Err(Malformed { at: at });
            };
            if (folded != plain) {
                (folds).push(Fold {
                    plain: plain,
                    folded: folded,
                });
            };
        }
        folds.clone()
    })
}

// pkg/regex/ucd/ucd.blood:69
pub fn ranges(mut s: &[u8]) -> Result<Vec<Range>, Malformed> {
    Ok({
        let mut rows: Vec<Range> = Vec::<Range>::new();
        let mut line: usize = 0;
        for _n in 0..s.len() {
            if (line >= s.len()) {
                break;
            };
            let mut end: usize = std_bytes_find_byte(&(s), line, s.len(), 10);
            let mut at: usize = ucd_spaces(s, line, end);
            line = (end + 1);
            if ((at == end) || ((s)[at] == 35)) {
                continue;
            };
            let mut lo: usize = (ucd_point(s, &mut (at), end))?;
            let mut hi: usize = lo;
            if ((at + 1) < end) && ((s)[at] == 46) && ((s)[(at + 1)] == 46) {
                at += 2;
                hi = (ucd_point(s, &mut (at), end))?;
                if (hi < lo) {
                    return Err(Malformed { at: at });
                };
            };
            at = ucd_spaces(s, at, end);
            if ((at >= end) || ((s)[at] != 59)) {
                return Err(Malformed { at: at });
            };
            let mut start: usize = ucd_spaces(s, (at + 1), end);
            at = start;
            for i in start..end {
                let mut b: u8 = (s)[i];
                if !((std_text_is_ascii_alpha(b) || std_text_is_ascii_digit(b)) || (b == 95)) {
                    break;
                };
                at = (i + 1);
            }
            if (at == start) {
                return Err(Malformed { at: at });
            };
            let mut property: String = (std_bytes_to_str(&(&(s)[start..at])))?;
            at = ucd_spaces(s, at, end);
            if (at < end) && ((s)[at] != 35) {
                return Err(Malformed { at: at });
            };
            (rows).push(Range {
                lo: lo,
                hi: hi,
                property: property.to_owned(),
            });
        }
        rows.clone()
    })
}

// pkg/regex/ucd/ucd.blood:114
#[inline]
pub fn ucd_vdigit(mut b: u8) -> usize {
    if (b >= b'0') && (b <= b'9') {
        (((b as usize) - 48) << 1)
    } else if (b >= b'A') && (b <= 86u8) {
        (((b as usize) - 55) << 1)
    } else if (b >= b'a') && (b <= b'z') {
        ((((b as usize) - 97) << 1) | 1)
    } else if (b >= 87u8) && (b <= b'Z') {
        ((((b as usize) - 61) << 1) | 1)
    } else if (b == b'+') {
        ((30 << 1) | 1)
    } else {
        ((31 << 1) | 1)
    }
}

// pkg/regex/ucd/ucd.blood:133
#[inline]
pub fn ucd_var_u(mut s: &str, mut at: &mut usize) -> usize {
    let mut val: usize = 0;
    let mut shift: usize = 0;
    {
        loop {
            let mut raw: usize = ucd_vdigit((s).as_bytes()[(*at)]);
            (*at) = ((*at) + 1);
            val = (val | ((raw >> 1) << shift));
            if ((raw & 1) == 0) {
                break val;
            };
            shift = (shift + 5);
        }
    }
}

// pkg/regex/ucd/ucd.blood:148
#[inline]
pub fn ucd_var_s(mut s: &str, mut at: &mut usize) -> i64 {
    let mut z: usize = ucd_var_u(&(s), &mut (*at));
    if ((z & 1) == 0) {
        ((z >> 1) as i64)
    } else {
        (0i64 - (((z >> 1) + 1) as i64))
    }
}

// pkg/regex/ucd/ucd.blood:154
pub fn ucd_decode_ranges(mut s: &str) -> Vec<Chars> {
    let mut out: Vec<Chars> = Vec::<Chars>::new();
    let mut at: usize = 0;
    let mut prev: usize = 0;
    while (at < (*s).len()) {
        let mut gap: usize = ucd_var_u(&(s), &mut (at));
        let mut span: usize = ucd_var_u(&(s), &mut (at));
        let mut lo: usize = (prev + gap);
        let mut hi: usize = (lo + span);
        (out).push(Chars {
            lo: lo,
            hi: (hi + 1),
        });
        prev = (hi + 1);
    }
    out.clone()
}

// pkg/regex/ucd/ucd.blood:170
pub const UCD_WORD: &'static str = "q197P401Pp10A0405M1U1jE4BE47010Hu31123106012101J1s21k41m51f1206i18m1101111108Q43TA5j24f317291I20GW12e3Ev140202n1IR4A5N158k21a4291I17212L1610332821238041142BA0102215412L16111111201441223073107FB218121L16111429121220F329961217212L1611142821227241142910G115321331101131323B4432132060E9GC121M1F2812137112202329G317121M19142812137161132912CC121s11214537429A5121H3N181026304510176921Dz15E19h1110141N101M2410161923a10N169B01010491d14J1H1d190z1j26n22f110502k11mA132610132i1132a1132610132E1y1132c222a1FGv2253lJ2G1P5k23A7L9LBJCC1211Ct2304129b121A6y27k15f2AU1B4BAh124Bl14P69g1R4+11S2A69D08Ur1m239H8Ct3Cx1893q12A5k122G21g15vG252f125271010101U2u11610321633254C5216F1r11J0S0D0GCt1a1H040291034601010131A235440Hi1nPt1wy1e768Cf110502x170FN96161616161616161Vp10vE2PE14244v221221z2135k11Z2HVq1FaG/n6a2muLd2n12m83RKs1191s3f182g32c2211017Lv140Jt1Cf2A96N301q12d1CS3a2EA6U1w19D296M3i2O22F24A5252596161k11D6W311296dZACM4q1ei8nB2j3g16C45B1C141011111l3b1kBI/12v1i1B4FGF31O2a141g4J97P401PBy235252522d1B1P1I111E2Dc1W3f2u1i40c4S3q1F0VVDT5k15T2d14714k1Z4296d14d14h18t1CA1E16111A1E16113t1Cw99LA7O51j118f25201l111302MAM9Ub2I11ALAPg2x161a231157121S2240a1S3Sd171TPv1ALAIDHo3i2x1s1Ds1Dh1896f1341MW7j11131G2x1a1A08a1VLk1KRM9g2VF9X170DO796u119438d1209e2431C10d1H1e163+1610131E197W1596317212L1611141921222060562634B910201f11910201317D1Tk25943Uf21089g5v128N5c1a230B9g1y1796JSQ2E4966z5W1f3j2L72027111T1128C9g272n12711R+1808j230Ii2h6a1F9681m118F9OT2L1Dj26111l13011188965111e1111579w9M9G1i134DAv20p2zSg3o3Hd6ms2a3Fpb1GLAWY35gIzv6z1gw1yH7U196o2196T24Bw193C99K5IqDm139g6/1a4k24y17Ga2111B1Ex/58vg1j19hx8316111c9F0T220E38lCei2k35C387931rc49gGn12M+G4358726U3u42XDu21g2112021231B10161a21327161R131410361tA2O1O1U1O1U1O1U1O1U1O172r1aGw14r180E0M41Eqc1U65v661G2611145Z1b10q3m13D2940bAUHz1wEj1w6k1fF613111E1e6B6j1l249gf131Q1110201913101060401010121110201010101011102316131310191G52141GuJP6P6Pgt29ga1/wj1a1zb46Z62bu5Eqj7FnJcn2ZGcp1kW45/c4qkxLp7";

// pkg/regex/ucd/ucd.blood:171
pub const UCD_WORD_CHK_CP: [u32; 16] = [
    0u32, 2140u32, 2788u32, 3252u32, 3898u32, 6170u32, 8206u32, 12687u32, 55292u32, 66518u32,
    68498u32, 70458u32, 72162u32, 92910u32, 120004u32, 125125u32,
];

// pkg/regex/ucd/ucd.blood:172
pub const UCD_WORD_CHK_OFF: [u16; 16] = [
    0u16, 114u16, 216u16, 316u16, 420u16, 536u16, 653u16, 770u16, 898u16, 1020u16, 1138u16,
    1260u16, 1375u16, 1505u16, 1635u16, 1756u16,
];

// pkg/regex/ucd/ucd.blood:175
pub const UCD_DIGIT: &'static str = "q19gr19g49g69YC9w39w39w39w39w39w39w39w39w39a39w39g29w89g29gW19g19m99a49g5969w59w29g4969goc19gL9g19g69M9w29wC9wyK9gm19ge2969YO9a49Y19q49w89wA9w39wB9g396Jm29gD9g39wK9w29w79g29gD9woG9gj29w29g49wG9wXN9uw2r1ak29gD9wF9x79vQ9wu49";

// pkg/regex/ucd/ucd.blood:178
pub const UCD_SPACE: &'static str = "94I0e30Q0/o50/l2AT150p10aZ30";

// pkg/regex/ucd/ucd.blood:181
pub const UCD_FOLD: &'static str = "b2s1a2u30oq1Bm1a2OCa2i1p12s1527F2Hn12o10r715260xG20eD13240YC10222WC20230+410uC10wC10220WC10+C20gD10cD10240gD10kD20mD15260uD10220uD30220uD10222sD23240wD1024028041022041022041H2JH2J0413240b610p31h12i10d82H2O0wcL10220fA10qcL30220fC10k410o4192/70i7l13260290i770m224k240a422+33a1a2IGa2V02D0G10X110r140T10l12N2O0l310/230x310/320220D10234d83Ua5G+1a2q2b12k1v12w10U1D2F/22b3k2a3pX2k2agEh10agE60agElPAFie20XeC10zeC10heC12deC20feC10xdC10hcC10gYe21027u2/X5n14/X5dAv42X40t330ZXE2/22i3EFGAFGEFGEFGAFH7FFEFa1EFGEFGEFG2F22t420H20jaEA6l540H70feE52F22h690fdE52F22/620DC2/722X720Hk90zvE40ZlG10leG70y1o1Ua1d102tPs1u1kW1+2a3a30220n/K10lo710n+K35260xbL10z/K10ZbL10XbL20230292ZdL2d32l332702okUn12a2R2c5D2GZ12h23240haf2192D0220pss23326J2K0hus210Zus210vus210bus210hus220drs210tss210jrs210aW11F2G0/210fus210pdf213240nws210240265260bet2P02XR+4/Yl2vYJ02Ya1s1a2/g1o2q2q5g2q2a6Ko2CSo2GCo282o2mx1e3a4q6k1a2qW2+1a2anL+1a2awUc2e2";

// pkg/regex/ucd/ucd.blood:184
pub const UCD_GC: &'static str = "0VP00M02H00J02H00D00E00H00I00H00C01H09801H02I01H0P000D00H00E00K00B00K0P100D00I00E00I0a1P00M00H03J00L00H00K00L00400F00I00Q00L00K00L00I01A00K00101H00K00A00400G02A00H0M000I0600N100I0710000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000110000010000010000010000010000010000010000010000110000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010100010000010000210100010000010100010200110300010100010200210100010100010000010000010100010000110000010100010200010000010100110040000210340000020010000020010000020010000010000010000010000010000010000010000010000110000010000010000010000010000010000010000010000010000110000020010000010200010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000610100010100110000010300010000010000010000010000e210040Q10H303K0B30DK04306K00300K0030GK0p3500000100000100300K00000120302100H00041K00000H0201001100010G01800c1100001102002100000100000100000100000100000100000100000100000100000100000100000100004100000100I0000010100110s100p1100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100L0450170000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010100010000010000010000010000010000010000110000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000011f1020305H0i1100H00C21L00J1m1500C00500H01500H01500H0058Q443401HB5Q02I01H00J01H01L0A500H00Q02H0V40030940K509803H0140050c3400H00406500Q00L05501301500L03501409802401L0040DH10Q0040050T40Q52y240A5004E980a1408501300L02H00320501J0L40350030850030250030452EH1O402520H1A45N400K05411Q5850i140030N500Q0V50060v1400500600500402607503600501600406509401501H09800H0030E40050161742142L416410433420500402603521621600500480641412401529801401J05A00L00J00400H0052150061544142L416411411411420512601541522530573410479801502400500HA150061841241L4164114144205004026045115006116005204F1401529800H00J7040551050161742142L416411414420500400600500603521621600571500641412401529800L00405AA050041543241343141041143143243B4416005016326126005204606E9802A05L00J00L5050260050741241M41F420500402503612513571512420421401529870H06A00L00400501600H0741241M4194144205004006005046105016116015716614114015298114006C150160841241i1401500402603512612600500400L42400606A02401529808A00L0541050161H43N418410426430542602510517669821600HCp1400501406540J05400307500H09801Hf1141041441N4104194005014085004244103165198234a10402L0EH00L00H02L01505L09809A00L00500L00500L00500D00E00D00E0160741d144D500604500H0150440A51d1517L00505L11L04H03L01Hf1k1401603500605500601501601500409805H0540160150340250040260140660240350C400501601505600500400609802600501L0f101005002k1100H0030210iA41342641041342i141342a141342641041342E41y141342c2422508H0JA3F409L6v2025120C0lJ400L00H0G400M0P400D00E3k2402H0290747H40250069I401500601H9H4015CC4124115Ct140150060650760050160A502H00302H00J00400529869A65H00C03H02500Q0050986c140030u147440150b140050045f24AU412503601502641600505602540L31H0980T4244Bl144P469800A3b1L0M401501600521H0u1400600500606510500600501607505609520509869866H00305H2D50070F5r1350060o1400500604500600504600501607411H09806H09L08508L02H0150060T40060350160150060250140980l1400500601502600500602501683H0d1407607501601534H0983240980T405301H0810000015k1022007H82500H0C50060650340050540050140060150045l110+130C10030b110e130/150000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000810000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000010000810700512502710700710700512502711001001001000710700D127107207107207107204111103000200K00102K02111103000202K03121103012K07104002K22111103000201K1AM04Q05C01H00F00G00D01F00G00D00F07H00N00O04Q00M08H00F00G03H01B02H00I00D00E0AH00I00H00B09H00M04Q19Q00A00325A02I00D00E00309A02I00D00E1C33a1JFC50370050270B5F1L00003L00001L00102001102000100L00001L00I04005L00000L00000L00000L03000L00103000103400101L01101004I00003100L00I01L00100L0FA0c1900000103900A01L44I04L01I03L00I01L00I01L00I06L00I0UL01I01L00I00L00I0UL0l8I07L00D00E00D00E0JL01I06L00D00E0q2L00I0TL0OI0h1L05I0h2LMALLX1A0n2L0LA0w5L00I08L00I0v1L07I0o3L00I0x7L00D00E00D00E00D00E00D00E00D00E00D00E00D00E0TA0l1L04I00D00E0UI00D00E00D00E00D00E00D00E00D00E0FI0/7L0c4I00D00E00D00E00D00E00D00E00D00E00D00E00D00E00D00E00D00E00D00E00D00E0+1I00D00E00D00E0VI00D00E0b8I0p1L0KI01L05I0g1L2VL1i3L0p100p1100000102001100000100000100000103000100001100005101302000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100001105L00000100000102500000153H00A01H0f111015012x1470300HE050M49641641641641641641641641V501H00F00G00F00G02H00F00G00H00F00G08H00C01H00C00H00F00G01H00F00G00D00E00D00E00D00E00D00E04H00309H01C03H00C00H00D0CH01L02H00D00E00D00E00D00E00D00E00Cc1PL1y2LCv6LQFL00M02H00L00300400900D00E00D00E00D00E00D00E00D00E01L00D00E00D00E00D00E00D00E00C00D01E00L08903501600C04301L02900300400H01L1v2421501K01300400C0z2400H0230045k141Z2411L03A09L0V40f1L90L0F40UL19A0TL07A00L0EA0VL09A0g1L0EA0/9L0/n640/1L0uqK40030wd143w1L9h1405301H0l8400302H0F4098014K0000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100400502700H09500H0030000010000010000010000010000010000010000010000010000010000010000010000010000010000010130150f2409901505H8MK08301K00000100000100000100000100000100000100002100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100000100307100000100000101000100000100000100000100000100301K000001000001004000001000021000001000001000001000001000001000001000001000001000001000001040001040001000001000001000001000001000001000001000001030001000001010001200001101101000001000001000001000L230000010040130010640050240050340050M401601500603L00535A01L00J00L6t1403H8160r140F601581H0986H505402H00400H0140050980R407501H0M40A5016B0H0S43250060o140050160350160150260CH10309841H0440050030840980441i1405501601501601592400507400500629823H0F400305402L0040060050060r14005004025014015044015004005004O1400301H0A400601501601H004013006005A542542549641641k1100K03308100301K4p210c1401600501600501600H0060052986dZA4CM44q144//1R0/h6S0nB42j34g161C4150400509400I0C41441041141141l340GKGkB400E00D0FL0/142v1470La1B400J02L0F506H00D00E00H6F500H01C01B00D00E00D00E00D00E00D00E00D00E00D00E00D00E00D00E01H00D00E03H02B02H13H00C00D00E00D00E00D00E02H00I00C02I10H00J01H4441g4420Q12H00J02H00D00E00H00I00H00C01H09801H02I01H0P000D00H00E00K00B00K0P100D00I00E00I00D00E00H00D00E01H0940030m140130U435425425422431J00I00K00L01J10L03I01LA2Q01L2B41P41I41141E42D4c1W3452H4m1A38L0u1903A0GL01A02L1CL30Lp1m1L005c4S43q14F050QA4V403A9J40090740095f140455T410H0d1447400H049k1h100h110n242986d104d114h148t14B0H0A01E01601101A11E11611113t14Cw949L4A74O531j13183f2542041l141143042M410H07A0M401L06A0U488Aq1I411454A0L405A30H0P450Ha2x1441A0140FA2n1A0040251155350341241S422540508A78H7S401A00H0S402Aa17400L0R401544A06H9v1436H0L427A0I457A0H473HC6Aq2i24x1s10Ds1175A0d140358986980340030040L034500C0030L181Iq6UA1j1411500C214G24x1350S409A0048L40A503A04HMH403503Hg1K406AKM49060050060u140E506H4JA0980050140150049250060m1402603501601501H00Q03H005A0Q2O47986250d1404500607519803H0040160048c1400501H0049150060p1402608501603403H03500H00600509800400H00402H1JABH41O402602501600500601505H005014005+1641041341E419400H6o140050260755986150161742142L4164114144115004016005036216226204606544016265345B941042041f1410402605510620613611600500600500400500401H11H815Tu1402607501602500600503404H09801H10H005024Up1402605500600503601500601501400H004898g5o140260352360150060150MH034015c1p1402607501600500601502H004B986CHJk1400500600501605500600500400H6986J8SQ420500600501603500604549801A02H00L064z5l1402608500601500He3V00V109808AC742042741141N405611621500600500400600400600502H998g2742g1402603521503600500400H004006R040950h1405500600403507H0058040550160250n140C500601502H00404HDi2479Hw5a1400HE986841e1400606515500600500404HA980IA31H0T42L5106065006015006015j2641141f140553051151650040058986541141V4046115116005006005004798w9I401501601H7150040060C41b140160453160050060050CH098005v204FKA07L03J0GLD0H0zS4g3o3914HBd64ms2a3401HDpb140FQ0050540E5AWY345gI4zv6T40B5026025098gw1yH47U419841H0o241986T424500HAp1406504H03L03300H00LA9816A1K45I4qD230h1401302H098g6V00V10MA03Hf3k244050040w167350C3a21300H003005B16Ex/548vg14j194hx8331631131c94F04T24204E348lC4ei2k345C438479420L01500H03QYW3p7L0986tDLm2n152M59t3LY1v7LAg1L2X1L01602502L05607Q07501L0650TL0350Y1LLb2L02500LW3JACJACw2L9OAh4P00P10P00611H10P00P10001102002102301700311011611A10P00P10101302701601P10101301401003601P10P00P10P00P10P00P10P00P10P00P10P00R12O000I0O100I0510O000I0O100I0510O000I0O100I0510O000I0O100I0510O000I0O100I0510000012r180/FL0w1503L0r1507L0050DL00501L04HF451E5qc1910040J1651v6651G52651151455Z13b105q3m1436506329840400LaAT4005Hl1403509850JqEQ4003035098w6T401500409840HaF641341141E41e6428A065j1b100b1106500349841HrOW1A00L02A00J03Am2m1A00L0EAc6341Q41141042041941341041046044041041041241141042041041041041041141042341641341341041941G45241441G4u11Io8l1L4d3LCEL2EL1EL1e1LACA0a5Ly1SLDl1L48L71LE5LW4W7L04K0xML4GL3CL3w3L4+2L6BL40LFBL4x1L89L6h1L8TL2BL41L+1tALCDL2CL39L5x1L7EL2AL68L7s4L1X2L098ga1/wj14a1zb446Z642bu54Eqj74FnJ4cn2ZG4cp1kW445/c44rcxL0QU/2Qa4p75qq/1Z//1S2Z//1S";

// pkg/regex/ucd/ucd.blood:188
pub fn is_word(mut c: u32) -> bool {
    if (c < 128u32) {
        return (((((c >= 48u32) && (c <= 57u32)) || ((c >= 65u32) && (c <= 90u32)))
            || ((c >= 97u32) && (c <= 122u32)))
            || (c == 95u32));
    };
    let mut k: usize = 0;
    for j in 1..16 {
        if ((UCD_WORD_CHK_CP)[j] <= c) {
            k = j;
        } else {
            break;
        };
    }
    let mut target: usize = (c as usize);
    let mut prev: usize = ((UCD_WORD_CHK_CP)[k] as usize);
    let mut at: usize = ((UCD_WORD_CHK_OFF)[k] as usize);
    while (at < UCD_WORD.len()) {
        let mut gap: usize = ucd_var_u(&(UCD_WORD), &mut (at));
        let mut span: usize = ucd_var_u(&(UCD_WORD), &mut (at));
        let mut lo: usize = (prev + gap);
        if (target < lo) {
            return false;
        };
        let mut hi: usize = (lo + span);
        if (target <= hi) {
            return true;
        };
        prev = (hi + 1);
    }
    false
}

// pkg/regex/ucd/ucd.blood:215
pub fn word_ranges() -> Vec<Chars> {
    ucd_decode_ranges(&(UCD_WORD))
}

// pkg/regex/ucd/ucd.blood:218
pub fn digit_ranges() -> Vec<Chars> {
    ucd_decode_ranges(&(UCD_DIGIT))
}

// pkg/regex/ucd/ucd.blood:221
pub fn space_ranges() -> Vec<Chars> {
    ucd_decode_ranges(&(UCD_SPACE))
}

// pkg/regex/ucd/ucd.blood:224
pub fn simple_folds() -> Vec<Fold> {
    let mut out: Vec<Fold> = Vec::<Fold>::new();
    let mut at: usize = 0;
    let mut prev: usize = 0;
    while (at < UCD_FOLD.len()) {
        let mut gap: usize = ucd_var_u(&(UCD_FOLD), &mut (at));
        let mut meta: usize = ucd_var_u(&(UCD_FOLD), &mut (at));
        let mut delta: i64 = ucd_var_s(&(UCD_FOLD), &mut (at));
        let mut p0: usize = (prev + gap);
        let mut count: usize = ((meta >> 1) + 1);
        let mut step: usize = ((meta & 1) + 1);
        for k in 0..count {
            let mut plain: usize = (p0 + (k * step));
            let mut folded: usize = (((plain as i64) + delta) as usize);
            (out).push(Fold {
                plain: plain,
                folded: folded,
            });
        }
        prev = p0;
    }
    out.clone()
}

// pkg/regex/ucd/ucd.blood:249
#[inline]
pub fn ucd_gc_mask(mut name: &str) -> usize {
    if ((*name).len() == 1) {
        let mut c: u8 = (name).as_bytes()[0];
        if (c == 76u8) {
            return 0x0000_001Fusize;
        };
        if (c == 77u8) {
            return 0x0000_00E0usize;
        };
        if (c == 78u8) {
            return 0x0000_0700usize;
        };
        if (c == 80u8) {
            return 0x0003_F800usize;
        };
        if (c == 83u8) {
            return 0x003C_0000usize;
        };
        if (c == b'Z') {
            return 0x01C0_0000usize;
        };
        if (c == 67u8) {
            return 0x3E00_0000usize;
        };
        return 0;
    };
    if ((*name).len() != 2) {
        return 0;
    };
    let mut a: u8 = (name).as_bytes()[0];
    let mut b: u8 = (name).as_bytes()[1];
    if (a == 76u8) {
        if (b == 117u8) {
            (1usize << 0)
        } else if (b == 108u8) {
            (1usize << 1)
        } else if (b == 116u8) {
            (1usize << 2)
        } else if (b == 109u8) {
            (1usize << 3)
        } else if (b == 111u8) {
            (1usize << 4)
        } else if ((b == 67u8) || (b == 38u8)) {
            0x0000_0007usize
        } else {
            0
        }
    } else if (a == 77u8) {
        if (b == 110u8) {
            (1usize << 5)
        } else if (b == 99u8) {
            (1usize << 6)
        } else if (b == 101u8) {
            (1usize << 7)
        } else {
            0
        }
    } else if (a == 78u8) {
        if (b == 100u8) {
            (1usize << 8)
        } else if (b == 108u8) {
            (1usize << 9)
        } else if (b == 111u8) {
            (1usize << 10)
        } else {
            0
        }
    } else if (a == 80u8) {
        if (b == 99u8) {
            (1usize << 11)
        } else if (b == 100u8) {
            (1usize << 12)
        } else if (b == 115u8) {
            (1usize << 13)
        } else if (b == 101u8) {
            (1usize << 14)
        } else if (b == 105u8) {
            (1usize << 15)
        } else if (b == b'f') {
            (1usize << 16)
        } else if (b == 111u8) {
            (1usize << 17)
        } else {
            0
        }
    } else if (a == 83u8) {
        if (b == 109u8) {
            (1usize << 18)
        } else if (b == 99u8) {
            (1usize << 19)
        } else if (b == 107u8) {
            (1usize << 20)
        } else if (b == 111u8) {
            (1usize << 21)
        } else {
            0
        }
    } else if (a == 90u8) {
        if (b == 115u8) {
            (1usize << 22)
        } else if (b == 108u8) {
            (1usize << 23)
        } else if (b == 112u8) {
            (1usize << 24)
        } else {
            0
        }
    } else if (a == 67u8) {
        if (b == 99u8) {
            (1usize << 25)
        } else if (b == b'f') {
            (1usize << 26)
        } else if (b == 115u8) {
            (1usize << 27)
        } else if (b == 111u8) {
            (1usize << 28)
        } else if (b == 110u8) {
            (1usize << 29)
        } else {
            0
        }
    } else {
        0
    }
}

// pkg/regex/ucd/ucd.blood:298
#[inline]
pub fn ucd_push_range(mut out: &mut Vec<Chars>, mut lo: usize, mut hi: usize) -> () {
    let mut n: usize = (*out).len();
    if (n > 0) && (lo <= ((*out)[(n - 1)]).hi) {
        let mut last: Chars = (*out)[(n - 1)];
        (*out)[(n - 1)] = Chars {
            lo: last.lo,
            hi: if (hi > last.hi) { hi } else { last.hi },
        };
    } else if (lo < hi) {
        (*out).push(Chars { lo: lo, hi: hi });
    };
}

// pkg/regex/ucd/ucd.blood:310
pub fn general_ranges(mut name: &str) -> Vec<Chars> {
    let mut mask: usize = ucd_gc_mask(&(name));
    let mut out: Vec<Chars> = Vec::<Chars>::new();
    if (mask == 0) {
        return out.clone();
    };
    let mut want_cn: bool = ((mask & (1usize << 29)) != 0);
    let mut at: usize = 0;
    let mut prev: usize = 0;
    while (at < UCD_GC.len()) {
        let mut gap: usize = ucd_var_u(&(UCD_GC), &mut (at));
        let mut span: usize = ucd_var_u(&(UCD_GC), &mut (at));
        let mut cid: usize = (ucd_vdigit((UCD_GC).as_bytes()[at]) >> 1);
        at = (at + 1);
        let mut lo: usize = (prev + gap);
        let mut hi: usize = ((lo + span) + 1);
        if want_cn && (lo > prev) {
            ucd_push_range(&mut (out), prev, lo);
        };
        if ((mask & (1usize << cid)) != 0) {
            ucd_push_range(&mut (out), lo, hi);
        };
        prev = hi;
    }
    if want_cn && (prev < 1114112) {
        ucd_push_range(&mut (out), prev, 1114112);
    };
    out.clone()
}

// pkg/regex/ucd/ucd.blood:334
pub fn gc_mask(mut name: &str) -> usize {
    ucd_gc_mask(&(name))
}

// pkg/regex/ucd/ucd.blood:338
pub const GC_LU: usize = (1usize << 0);

// pkg/regex/ucd/ucd.blood:339
pub const GC_LT: usize = (1usize << 2);

// pkg/regex/ucd/ucd.blood:340
pub const GC_CS: usize = (1usize << 27);

// pkg/regex/ucd/ucd.blood:345
pub fn gc_mask_fold(mut raw: &str) -> usize {
    let mut norm: String = normalize_prop_name(&(raw));
    if ((norm.len() == 0) || (norm.len() > 2)) {
        return 0;
    };
    let mut first: u8 = (norm).as_bytes()[0];
    if (first >= 128u8) {
        return 0;
    };
    let mut up0: u8 = if (first >= 97u8) && (first <= 122u8) {
        (first - 32u8)
    } else {
        first
    };
    let mut cand: String = "".to_owned();
    (cand).push((up0) as char);
    if (norm.len() == 1) {
        return ucd_gc_mask(&(cand));
    };
    let mut second: u8 = (norm).as_bytes()[1];
    if (second >= 128u8) {
        return 0;
    };
    if (up0 == 76u8) && (second == 99u8) {
        return ucd_gc_mask("LC");
    };
    (cand).push((second) as char);
    ucd_gc_mask(&(cand))
}

// pkg/regex/ucd/ucd.blood:361
#[derive(Clone, Debug, PartialEq)]
pub struct GcLongAlias {
    pub alias: &'static str,
    pub mask: usize,
}

// pkg/regex/ucd/ucd.blood:363
pub const UCD_GC_LONG_ALIASES: [GcLongAlias; 74] = [
    GcLongAlias {
        alias: "l",
        mask: 0x0000_001Fusize,
    },
    GcLongAlias {
        alias: "letter",
        mask: 0x0000_001Fusize,
    },
    GcLongAlias {
        alias: "lc",
        mask: 0x0000_0007usize,
    },
    GcLongAlias {
        alias: "l&",
        mask: 0x0000_0007usize,
    },
    GcLongAlias {
        alias: "casedletter",
        mask: 0x0000_0007usize,
    },
    GcLongAlias {
        alias: "lu",
        mask: (1usize << 0),
    },
    GcLongAlias {
        alias: "uppercaseletter",
        mask: (1usize << 0),
    },
    GcLongAlias {
        alias: "ll",
        mask: (1usize << 1),
    },
    GcLongAlias {
        alias: "lowercaseletter",
        mask: (1usize << 1),
    },
    GcLongAlias {
        alias: "lt",
        mask: (1usize << 2),
    },
    GcLongAlias {
        alias: "titlecaseletter",
        mask: (1usize << 2),
    },
    GcLongAlias {
        alias: "lm",
        mask: (1usize << 3),
    },
    GcLongAlias {
        alias: "modifierletter",
        mask: (1usize << 3),
    },
    GcLongAlias {
        alias: "lo",
        mask: (1usize << 4),
    },
    GcLongAlias {
        alias: "otherletter",
        mask: (1usize << 4),
    },
    GcLongAlias {
        alias: "m",
        mask: 0x0000_00E0usize,
    },
    GcLongAlias {
        alias: "mark",
        mask: 0x0000_00E0usize,
    },
    GcLongAlias {
        alias: "combiningmark",
        mask: 0x0000_00E0usize,
    },
    GcLongAlias {
        alias: "mn",
        mask: (1usize << 5),
    },
    GcLongAlias {
        alias: "nonspacingmark",
        mask: (1usize << 5),
    },
    GcLongAlias {
        alias: "mc",
        mask: (1usize << 6),
    },
    GcLongAlias {
        alias: "spacingmark",
        mask: (1usize << 6),
    },
    GcLongAlias {
        alias: "me",
        mask: (1usize << 7),
    },
    GcLongAlias {
        alias: "enclosingmark",
        mask: (1usize << 7),
    },
    GcLongAlias {
        alias: "n",
        mask: 0x0000_0700usize,
    },
    GcLongAlias {
        alias: "number",
        mask: 0x0000_0700usize,
    },
    GcLongAlias {
        alias: "nd",
        mask: (1usize << 8),
    },
    GcLongAlias {
        alias: "decimalnumber",
        mask: (1usize << 8),
    },
    GcLongAlias {
        alias: "digit",
        mask: (1usize << 8),
    },
    GcLongAlias {
        alias: "nl",
        mask: (1usize << 9),
    },
    GcLongAlias {
        alias: "letternumber",
        mask: (1usize << 9),
    },
    GcLongAlias {
        alias: "no",
        mask: (1usize << 10),
    },
    GcLongAlias {
        alias: "othernumber",
        mask: (1usize << 10),
    },
    GcLongAlias {
        alias: "p",
        mask: 0x0003_F800usize,
    },
    GcLongAlias {
        alias: "punctuation",
        mask: 0x0003_F800usize,
    },
    GcLongAlias {
        alias: "punct",
        mask: 0x0003_F800usize,
    },
    GcLongAlias {
        alias: "pc",
        mask: (1usize << 11),
    },
    GcLongAlias {
        alias: "connectorpunctuation",
        mask: (1usize << 11),
    },
    GcLongAlias {
        alias: "pd",
        mask: (1usize << 12),
    },
    GcLongAlias {
        alias: "dashpunctuation",
        mask: (1usize << 12),
    },
    GcLongAlias {
        alias: "ps",
        mask: (1usize << 13),
    },
    GcLongAlias {
        alias: "openpunctuation",
        mask: (1usize << 13),
    },
    GcLongAlias {
        alias: "pe",
        mask: (1usize << 14),
    },
    GcLongAlias {
        alias: "closepunctuation",
        mask: (1usize << 14),
    },
    GcLongAlias {
        alias: "pi",
        mask: (1usize << 15),
    },
    GcLongAlias {
        alias: "initialpunctuation",
        mask: (1usize << 15),
    },
    GcLongAlias {
        alias: "pf",
        mask: (1usize << 16),
    },
    GcLongAlias {
        alias: "finalpunctuation",
        mask: (1usize << 16),
    },
    GcLongAlias {
        alias: "po",
        mask: (1usize << 17),
    },
    GcLongAlias {
        alias: "otherpunctuation",
        mask: (1usize << 17),
    },
    GcLongAlias {
        alias: "s",
        mask: 0x003C_0000usize,
    },
    GcLongAlias {
        alias: "symbol",
        mask: 0x003C_0000usize,
    },
    GcLongAlias {
        alias: "sm",
        mask: (1usize << 18),
    },
    GcLongAlias {
        alias: "mathsymbol",
        mask: (1usize << 18),
    },
    GcLongAlias {
        alias: "sc",
        mask: (1usize << 19),
    },
    GcLongAlias {
        alias: "currencysymbol",
        mask: (1usize << 19),
    },
    GcLongAlias {
        alias: "sk",
        mask: (1usize << 20),
    },
    GcLongAlias {
        alias: "modifiersymbol",
        mask: (1usize << 20),
    },
    GcLongAlias {
        alias: "so",
        mask: (1usize << 21),
    },
    GcLongAlias {
        alias: "othersymbol",
        mask: (1usize << 21),
    },
    GcLongAlias {
        alias: "z",
        mask: 0x01C0_0000usize,
    },
    GcLongAlias {
        alias: "separator",
        mask: 0x01C0_0000usize,
    },
    GcLongAlias {
        alias: "zs",
        mask: (1usize << 22),
    },
    GcLongAlias {
        alias: "spaceseparator",
        mask: (1usize << 22),
    },
    GcLongAlias {
        alias: "zl",
        mask: (1usize << 23),
    },
    GcLongAlias {
        alias: "lineseparator",
        mask: (1usize << 23),
    },
    GcLongAlias {
        alias: "zp",
        mask: (1usize << 24),
    },
    GcLongAlias {
        alias: "paragraphseparator",
        mask: (1usize << 24),
    },
    GcLongAlias {
        alias: "c",
        mask: 0x3E00_0000usize,
    },
    GcLongAlias {
        alias: "other",
        mask: 0x3E00_0000usize,
    },
    GcLongAlias {
        alias: "cc",
        mask: (1usize << 25),
    },
    GcLongAlias {
        alias: "control",
        mask: (1usize << 25),
    },
    GcLongAlias {
        alias: "cntrl",
        mask: (1usize << 25),
    },
    GcLongAlias {
        alias: "cf",
        mask: (1usize << 26),
    },
];

// pkg/regex/ucd/ucd.blood:441
pub fn gc_mask_long(mut raw: &str) -> usize {
    let mut sep: usize = ucd_sc_sep(&(raw));
    let mut start: usize = 0;
    if (sep < (*raw).len()) {
        if !(ucd_sc_eq_norm(&(raw), 0, sep, "gc"))
            && !(ucd_sc_eq_norm(&(raw), 0, sep, "generalcategory"))
        {
            return 0;
        };
        start = (sep + 1);
    };
    for i in 0..UCD_GC_LONG_ALIASES.len() {
        if ucd_sc_eq_norm(
            &(raw),
            start,
            (*raw).len(),
            &(((UCD_GC_LONG_ALIASES)[i]).alias),
        ) {
            return ((UCD_GC_LONG_ALIASES)[i]).mask;
        };
    }
    if ucd_sc_eq_norm(&(raw), start, (*raw).len(), "format") {
        return (1usize << 26);
    };
    if (ucd_sc_eq_norm(&(raw), start, (*raw).len(), "cs")
        || ucd_sc_eq_norm(&(raw), start, (*raw).len(), "surrogate"))
    {
        return (1usize << 27);
    };
    if (ucd_sc_eq_norm(&(raw), start, (*raw).len(), "co")
        || ucd_sc_eq_norm(&(raw), start, (*raw).len(), "privateuse"))
    {
        return (1usize << 28);
    };
    if (ucd_sc_eq_norm(&(raw), start, (*raw).len(), "cn")
        || ucd_sc_eq_norm(&(raw), start, (*raw).len(), "unassigned"))
    {
        return (1usize << 29);
    };
    0
}

// pkg/regex/ucd/ucd.blood:465
pub fn decode_gc() -> Vec<usize> {
    let mut out: Vec<usize> = Vec::<usize>::new();
    let mut at: usize = 0;
    let mut prev: usize = 0;
    while (at < UCD_GC.len()) {
        let mut gap: usize = ucd_var_u(&(UCD_GC), &mut (at));
        let mut span: usize = ucd_var_u(&(UCD_GC), &mut (at));
        let mut cid: usize = (ucd_vdigit((UCD_GC).as_bytes()[at]) >> 1);
        at = (at + 1);
        let mut lo: usize = (prev + gap);
        let mut hi: usize = ((lo + span) + 1);
        (out).push(((lo | (hi << 21)) | (cid << 42)));
        prev = hi;
    }
    out.clone()
}

// pkg/regex/ucd/ucd.blood:484
pub fn general_ranges_from(mut table: &[usize], mut mask: usize) -> Vec<Chars> {
    let mut out: Vec<Chars> = Vec::<Chars>::new();
    if (mask == 0) {
        return out.clone();
    };
    let mut want_cn: bool = ((mask & (1usize << 29)) != 0);
    let mut cp_mask: usize = ((1usize << 21) - 1);
    let mut prev: usize = 0;
    for i in 0..table.len() {
        let mut entry: usize = (table)[i];
        let mut lo: usize = (entry & cp_mask);
        let mut hi: usize = ((entry >> 21) & cp_mask);
        let mut cid: usize = ((entry >> 42) & 31);
        if want_cn && (lo > prev) {
            ucd_push_range(&mut (out), prev, lo);
        };
        if ((mask & (1usize << cid)) != 0) {
            ucd_push_range(&mut (out), lo, hi);
        };
        prev = hi;
    }
    if want_cn && (prev < 1114112) {
        ucd_push_range(&mut (out), prev, 1114112);
    };
    out.clone()
}
