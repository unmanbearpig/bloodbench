// Ported from apps/bgrep/walk/types.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/walk/types.blood:8
#[derive(Clone, Debug, PartialEq)]
pub struct TypeDef {
    pub name: String,
    pub globs: Vec<String>,
}

// apps/bgrep/walk/types.blood:13
#[derive(Clone, Debug, PartialEq)]
pub struct TypeRule {
    pub include: bool,
    pub exts: Vec<String>,
    pub globs: Vec<walk_Glob>,
    pub neg_globs: Vec<walk_Glob>,
}

// apps/bgrep/walk/types.blood:21
#[derive(Clone, Debug, PartialEq)]
pub struct TypeFilter {
    pub rules: Vec<TypeRule>,
    pub has_inc: bool,
    pub has_exc: bool,
}

// apps/bgrep/walk/types.blood:27
pub fn clone_type_rule(mut rule: &TypeRule) -> TypeRule {
    let mut exts: Vec<String> = Vec::<String>::with_capacity(((*rule).exts).len());
    for s in ((*rule).exts).iter().cloned() {
        (exts).push((s).to_owned());
    }
    let mut globs: Vec<walk_Glob> = Vec::<walk_Glob>::with_capacity(((*rule).globs).len());
    for g in ((*rule).globs).iter().cloned() {
        (globs).push((g).clone());
    }
    let mut neg_globs: Vec<walk_Glob> = Vec::<walk_Glob>::with_capacity(((*rule).neg_globs).len());
    for g in ((*rule).neg_globs).iter().cloned() {
        (neg_globs).push((g).clone());
    }
    TypeRule {
        include: (*rule).include,
        exts: exts.clone(),
        globs: globs.clone(),
        neg_globs: neg_globs.clone(),
    }
}

// apps/bgrep/walk/types.blood:43
pub fn clone_type_filter(mut tf: &TypeFilter) -> TypeFilter {
    let mut rules: Vec<TypeRule> = Vec::<TypeRule>::with_capacity(((*tf).rules).len());
    for r in ((*tf).rules).iter().cloned() {
        (rules).push(clone_type_rule(&(r)));
    }
    TypeFilter {
        rules: rules.clone(),
        has_inc: (*tf).has_inc,
        has_exc: (*tf).has_exc,
    }
}

// apps/bgrep/walk/types.blood:53
pub fn TypeFilter_empty() -> TypeFilter {
    TypeFilter {
        rules: vec![],
        has_inc: false,
        has_exc: false,
    }
}

// apps/bgrep/walk/types.blood:61
pub fn builtin_type_pairs() -> [(String, String); 249] {
    [("ada".to_owned(),"*.adb, *.ads".to_owned()),("agda".to_owned(),"*.agda, *.lagda".to_owned()),("aidl".to_owned(),"*.aidl".to_owned()),("alire".to_owned(),"alire.toml".to_owned()),("amake".to_owned(),"*.bp, *.mk".to_owned()),("asciidoc".to_owned(),"*.adoc, *.asc, *.asciidoc".to_owned()),("asm".to_owned(),"*.S, *.asm, *.s".to_owned()),("asp".to_owned(),"*.ascx, *.ascx.cs, *.ascx.vb, *.asp, *.aspx, *.aspx.cs, *.aspx.vb".to_owned()),("ats".to_owned(),"*.ats, *.dats, *.hats, *.sats".to_owned()),("avro".to_owned(),"*.avdl, *.avpr, *.avsc".to_owned()),("awk".to_owned(),"*.awk".to_owned()),("bat".to_owned(),"*.bat".to_owned()),("batch".to_owned(),"*.bat".to_owned()),("bazel".to_owned(),"*.BUILD, *.bazel, *.bazelrc, *.bzl, BUILD, MODULE.bazel, WORKSPACE, WORKSPACE.bazel, WORKSPACE.bzlmod".to_owned()),("bitbake".to_owned(),"*.bb, *.bbappend, *.bbclass, *.conf, *.inc".to_owned()),("blood".to_owned(),"*.blood".to_owned()),("boxlang".to_owned(),"*.bx, *.bxm, *.bxs".to_owned()),("brotli".to_owned(),"*.br".to_owned()),("buildstream".to_owned(),"*.bst".to_owned()),("bzip2".to_owned(),"*.bz2, *.tbz2".to_owned()),("c".to_owned(),"*.[chH], *.[chH].in, *.cats".to_owned()),("c3".to_owned(),"*.c3, *.c3i, *.c3t".to_owned()),("cabal".to_owned(),"*.cabal".to_owned()),("candid".to_owned(),"*.did".to_owned()),("carp".to_owned(),"*.carp".to_owned()),("cbor".to_owned(),"*.cbor".to_owned()),("ceylon".to_owned(),"*.ceylon".to_owned()),("cfg".to_owned(),"*.cfg, *.conf, *.config, *.ini".to_owned()),("cfml".to_owned(),"*.cfc, *.cfm".to_owned()),("clj".to_owned(),"*.clj, *.cljc, *.cljs, *.cljx".to_owned()),("clojure".to_owned(),"*.clj, *.cljc, *.cljs, *.cljx".to_owned()),("cmake".to_owned(),"*.cmake, CMakeLists.txt".to_owned()),("cmd".to_owned(),"*.bat, *.cmd".to_owned()),("cml".to_owned(),"*.cml".to_owned()),("coffeescript".to_owned(),"*.coffee".to_owned()),("config".to_owned(),"*.cfg, *.conf, *.config, *.ini".to_owned()),("container".to_owned(),"*Containerfile*, *Dockerfile*".to_owned()),("coq".to_owned(),"*.v".to_owned()),("cpp".to_owned(),"*.[ChH], *.[ChH].in, *.[ch]pp, *.[ch]pp.in, *.[ch]xx, *.[ch]xx.in, *.cc, *.cc.in, *.hh, *.hh.in, *.inl".to_owned()),("creole".to_owned(),"*.creole".to_owned()),("crystal".to_owned(),"*.cr, *.ecr, Projectfile, shard.yml".to_owned()),("cs".to_owned(),"*.cs".to_owned()),("csharp".to_owned(),"*.cs".to_owned()),("cshtml".to_owned(),"*.cshtml".to_owned()),("csproj".to_owned(),"*.csproj".to_owned()),("css".to_owned(),"*.css, *.scss".to_owned()),("csv".to_owned(),"*.csv".to_owned()),("cuda".to_owned(),"*.cu, *.cuh".to_owned()),("cython".to_owned(),"*.pxd, *.pxi, *.pyx".to_owned()),("d".to_owned(),"*.d".to_owned()),("dart".to_owned(),"*.dart".to_owned()),("devicetree".to_owned(),"*.dts, *.dtsi, *.dtso".to_owned()),("dhall".to_owned(),"*.dhall".to_owned()),("diff".to_owned(),"*.diff, *.patch".to_owned()),("dita".to_owned(),"*.dita, *.ditamap, *.ditaval".to_owned()),("docker".to_owned(),"*Dockerfile*".to_owned()),("dockercompose".to_owned(),"docker-compose.*.yml, docker-compose.yml".to_owned()),("dockerfile".to_owned(),"*Dockerfile*".to_owned()),("dts".to_owned(),"*.dts, *.dtsi".to_owned()),("dvc".to_owned(),"*.dvc, Dvcfile".to_owned()),("ebuild".to_owned(),"*.ebuild, *.eclass".to_owned()),("edn".to_owned(),"*.edn".to_owned()),("elisp".to_owned(),"*.el".to_owned()),("elixir".to_owned(),"*.eex, *.ex, *.exs, *.heex, *.leex, *.livemd".to_owned()),("elm".to_owned(),"*.elm".to_owned()),("erb".to_owned(),"*.erb".to_owned()),("erl".to_owned(),"*.erl, *.hrl".to_owned()),("erlang".to_owned(),"*.erl, *.hrl".to_owned()),("ex".to_owned(),"*.eex, *.ex, *.exs, *.heex, *.leex, *.livemd".to_owned()),("fennel".to_owned(),"*.fnl".to_owned()),("fidl".to_owned(),"*.fidl".to_owned()),("fish".to_owned(),"*.fish".to_owned()),("flatbuffers".to_owned(),"*.fbs".to_owned()),("fortran".to_owned(),"*.F, *.F77, *.F90, *.F95, *.f, *.f77, *.f90, *.f95, *.pfo".to_owned()),("fsharp".to_owned(),"*.fs, *.fsi, *.fsx".to_owned()),("fut".to_owned(),"*.fut".to_owned()),("gap".to_owned(),"*.g, *.gap, *.gd, *.gi, *.tst".to_owned()),("gdscript".to_owned(),"*.gd".to_owned()),("gleam".to_owned(),"*.gleam".to_owned()),("glsl".to_owned(),"*.comp, *.frag, *.geom, *.glsl, *.tesc, *.tese, *.vert".to_owned()),("gn".to_owned(),"*.gn, *.gni".to_owned()),("go".to_owned(),"*.go".to_owned()),("gprbuild".to_owned(),"*.gpr".to_owned()),("gradle".to_owned(),"*.gradle, *.gradle.kts, gradle-wrapper.*, gradle.properties, gradlew, gradlew.bat".to_owned()),("graphql".to_owned(),"*.graphql, *.graphqls".to_owned()),("groovy".to_owned(),"*.gradle, *.groovy".to_owned()),("gzip".to_owned(),"*.gz, *.tgz".to_owned()),("h".to_owned(),"*.h, *.hh, *.hpp".to_owned()),("haml".to_owned(),"*.haml".to_owned()),("hare".to_owned(),"*.ha".to_owned()),("haskell".to_owned(),"*.c2hs, *.cpphs, *.hs, *.hsc, *.lhs".to_owned()),("hbs".to_owned(),"*.hbs".to_owned()),("hs".to_owned(),"*.hs, *.lhs".to_owned()),("html".to_owned(),"*.ejs, *.htm, *.html".to_owned()),("hurl".to_owned(),"*.hurl".to_owned()),("hy".to_owned(),"*.hy".to_owned()),("idris".to_owned(),"*.idr, *.lidr".to_owned()),("ini".to_owned(),"*.cfg, *.conf, *.config, *.ini".to_owned()),("janet".to_owned(),"*.janet".to_owned()),("java".to_owned(),"*.java, *.jsp, *.jspx, *.properties".to_owned()),("javascript".to_owned(),"*.cjs, *.js, *.jsx, *.mjs, *.vue".to_owned()),("jinja".to_owned(),"*.j2, *.jinja, *.jinja2".to_owned()),("jl".to_owned(),"*.jl".to_owned()),("js".to_owned(),"*.cjs, *.js, *.jsx, *.mjs, *.vue".to_owned()),("json".to_owned(),"*.json, *.sarif, composer.lock".to_owned()),("jsonl".to_owned(),"*.jsonl".to_owned()),("julia".to_owned(),"*.jl".to_owned()),("jupyter".to_owned(),"*.ipynb, *.jpynb".to_owned()),("k".to_owned(),"*.k".to_owned()),("kconfig".to_owned(),"Kconfig, Kconfig.*".to_owned()),("kotlin".to_owned(),"*.kt, *.kts".to_owned()),("kt".to_owned(),"*.kt, *.kts".to_owned()),("lean".to_owned(),"*.lean".to_owned()),("less".to_owned(),"*.less".to_owned()),("license".to_owned(),"*[.-]LICEN[CS]E*, AGPL-*[0-9]*, APACHE-*[0-9]*, BSD-*[0-9]*, CC-BY-*, COPYING, COPYING[.-]*, COPYRIGHT, COPYRIGHT[.-]*, EULA, EULA[.-]*, GFDL-*[0-9]*, GNU-*[0-9]*, GPL-*[0-9]*, LGPL-*[0-9]*, LICEN[CS]E, LICEN[CS]E[.-]*, MIT-*[0-9]*, MPL-*[0-9]*, NOTICE, NOTICE[.-]*, OFL-*[0-9]*, PATENTS, PATENTS[.-]*, UNLICEN[CS]E, UNLICEN[CS]E[.-]*, agpl[.-]*, gpl[.-]*, lgpl[.-]*, licen[cs]e, licen[cs]e.*".to_owned()),("lilypond".to_owned(),"*.ily, *.ly".to_owned()),("lisp".to_owned(),"*.el, *.jl, *.lisp, *.lsp".to_owned()),("llvm".to_owned(),"*.ll".to_owned()),("lock".to_owned(),"*.lock, .terraform.lock.hcl, gradle.lockfile, package-lock.json, pnpm-lock.yaml, pylock*.toml".to_owned()),("log".to_owned(),"*.log".to_owned()),("lua".to_owned(),"*.lua".to_owned()),("lz4".to_owned(),"*.lz4".to_owned()),("lzma".to_owned(),"*.lzma".to_owned()),("m4".to_owned(),"*.ac, *.m4".to_owned()),("make".to_owned(),"*.mak, *.mk, Makefile.*, [Gg][Nn][Uu]makefile, [Gg][Nn][Uu]makefile.am, [Gg][Nn][Uu]makefile.in, [Mm]akefile, [Mm]akefile.am, [Mm]akefile.in".to_owned()),("mako".to_owned(),"*.mako, *.mao".to_owned()),("man".to_owned(),"*.[0-9][cEFMmpSx], *.[0-9lnpx]".to_owned()),("markdown".to_owned(),"*.markdown, *.md, *.mdown, *.mdwn, *.mdx, *.mkd, *.mkdn".to_owned()),("matlab".to_owned(),"*.m".to_owned()),("md".to_owned(),"*.markdown, *.md, *.mdown, *.mdwn, *.mdx, *.mkd, *.mkdn".to_owned()),("meson".to_owned(),"meson.build, meson.options, meson_options.txt".to_owned()),("metal".to_owned(),"*.metal".to_owned()),("minified".to_owned(),"*.min.css, *.min.html, *.min.js".to_owned()),("mint".to_owned(),"*.mint".to_owned()),("mk".to_owned(),"mkfile".to_owned()),("ml".to_owned(),"*.ml".to_owned()),("mojo".to_owned(),"*.mojo".to_owned()),("motoko".to_owned(),"*.mo".to_owned()),("msbuild".to_owned(),"*.csproj, *.fsproj, *.proj, *.props, *.sln, *.slnf, *.slnx, *.targets, *.vcxproj".to_owned()),("nim".to_owned(),"*.nim, *.nimble, *.nimf, *.nims".to_owned()),("ninja".to_owned(),"*.ninja".to_owned()),("nix".to_owned(),"*.nix".to_owned()),("objc".to_owned(),"*.h, *.m".to_owned()),("objcpp".to_owned(),"*.h, *.mm".to_owned()),("ocaml".to_owned(),"*.ml, *.mli, *.mll, *.mly".to_owned()),("org".to_owned(),"*.org, *.org_archive".to_owned()),("pants".to_owned(),"BUILD".to_owned()),("pascal".to_owned(),"*.dpr, *.inc, *.lpr, *.pas, *.pp".to_owned()),("pdf".to_owned(),"*.pdf".to_owned()),("perl".to_owned(),"*.PL, *.perl, *.pl, *.plh, *.plx, *.pm, *.t".to_owned()),("php".to_owned(),"*.php, *.php3, *.php4, *.php5, *.php7, *.php8, *.pht, *.phtml".to_owned()),("pkgbuild".to_owned(),"PKGBUILD".to_owned()),("pl".to_owned(),"*.PL, *.perl, *.pl, *.plh, *.plx, *.pm, *.t".to_owned()),("po".to_owned(),"*.po".to_owned()),("pod".to_owned(),"*.pod".to_owned()),("postscript".to_owned(),"*.eps, *.ps".to_owned()),("powershell".to_owned(),"*.cdxml, *.ps1, *.ps1xml, *.psc1, *.psd1, *.psm1, *.psr, *.psrc, *.pssc, *.psxml".to_owned()),("prolog".to_owned(),"*.P, *.pl, *.pro, *.prolog".to_owned()),("proto".to_owned(),"*.proto".to_owned()),("protobuf".to_owned(),"*.proto".to_owned()),("ps".to_owned(),"*.cdxml, *.ps1, *.ps1xml, *.psc1, *.psd1, *.psm1, *.psr, *.psrc, *.pssc, *.psxml".to_owned()),("puppet".to_owned(),"*.epp, *.erb, *.pp, *.rb".to_owned()),("purs".to_owned(),"*.purs".to_owned()),("pwsh".to_owned(),"*.cdxml, *.ps1, *.ps1xml, *.psc1, *.psd1, *.psm1, *.psr, *.psrc, *.pssc, *.psxml".to_owned()),("py".to_owned(),"*.py, *.pyi".to_owned()),("python".to_owned(),"*.py, *.pyi".to_owned()),("qmake".to_owned(),"*.prf, *.pri, *.pro".to_owned()),("qml".to_owned(),"*.qml".to_owned()),("qrc".to_owned(),"*.qrc".to_owned()),("qui".to_owned(),"*.ui".to_owned()),("r".to_owned(),"*.R, *.Rmd, *.Rnw, *.r, *.rmd, *.rnw".to_owned()),("racket".to_owned(),"*.rkt".to_owned()),("raku".to_owned(),"*.p6, *.pl6, *.pm6, *.raku, *.rakudoc, *.rakumod, *.rakutest".to_owned()),("rb".to_owned(),"*.gemspec, *.rake, *.rb, *.rbw, .irbrc, Gemfile, Rakefile, config.ru".to_owned()),("rdoc".to_owned(),"*.rdoc".to_owned()),("readme".to_owned(),"*README, README*".to_owned()),("reasonml".to_owned(),"*.re, *.rei".to_owned()),("red".to_owned(),"*.r, *.red, *.reds".to_owned()),("rego".to_owned(),"*.rego".to_owned()),("rescript".to_owned(),"*.res, *.resi".to_owned()),("robot".to_owned(),"*.robot".to_owned()),("rocq".to_owned(),"*.v".to_owned()),("rs".to_owned(),"*.rs".to_owned()),("rst".to_owned(),"*.rst".to_owned()),("ruby".to_owned(),"*.gemspec, *.rake, *.rb, *.rbw, .irbrc, Gemfile, Rakefile, config.ru".to_owned()),("rust".to_owned(),"*.rs".to_owned()),("sass".to_owned(),"*.sass, *.scss".to_owned()),("scala".to_owned(),"*.sbt, *.scala".to_owned()),("scdoc".to_owned(),"*.scd, *.scdoc".to_owned()),("scheme".to_owned(),"*.sc, *.scm, *.sld, *.ss".to_owned()),("scss".to_owned(),"*.scss".to_owned()),("seed7".to_owned(),"*.s7i, *.sd7".to_owned()),("sh".to_owned(),"*.bash, *.bashrc, *.csh, *.cshrc, *.env, *.ksh, *.kshrc, *.sh, *.tcsh, *.zsh, .bash_login, .bash_logout, .bash_profile, .bashrc, .cshrc, .env, .kshrc, .login, .logout, .profile, .tcshrc, .zlogin, .zlogout, .zprofile, .zshenv, .zshrc, bash_login, bash_logout, bash_profile, bashrc, profile, zlogin, zlogout, zprofile, zshenv, zshrc".to_owned()),("slim".to_owned(),"*.skim, *.slim, *.slime".to_owned()),("smarty".to_owned(),"*.tpl".to_owned()),("sml".to_owned(),"*.sig, *.sml".to_owned()),("sol".to_owned(),"*.sol".to_owned()),("solidity".to_owned(),"*.sol".to_owned()),("soy".to_owned(),"*.soy".to_owned()),("spark".to_owned(),"*.spark".to_owned()),("spec".to_owned(),"*.spec".to_owned()),("sql".to_owned(),"*.psql, *.sql".to_owned()),("ssa".to_owned(),"*.ssa".to_owned()),("stylus".to_owned(),"*.styl".to_owned()),("sv".to_owned(),"*.h, *.sv, *.svh, *.v, *.vg".to_owned()),("svelte".to_owned(),"*.svelte, *.svelte.ts".to_owned()),("svg".to_owned(),"*.svg".to_owned()),("swift".to_owned(),"*.swift".to_owned()),("swig".to_owned(),"*.def, *.i".to_owned()),("systemd".to_owned(),"*.automount, *.conf, *.device, *.link, *.mount, *.path, *.scope, *.service, *.slice, *.socket, *.swap, *.target, *.timer".to_owned()),("taskpaper".to_owned(),"*.taskpaper".to_owned()),("tcl".to_owned(),"*.tcl".to_owned()),("tex".to_owned(),"*.bib, *.cls, *.dtx, *.ins, *.ltx, *.sty, *.tex".to_owned()),("texinfo".to_owned(),"*.texi".to_owned()),("textile".to_owned(),"*.textile".to_owned()),("tf".to_owned(),"*.terraform.lock.hcl, *.terraformrc, *.tf, *.tf.json, *.tfrc, *.tfvars, *.tfvars.json, terraform.rc".to_owned()),("thrift".to_owned(),"*.thrift".to_owned()),("toit".to_owned(),"*.toit".to_owned()),("toml".to_owned(),"*.toml, Cargo.lock".to_owned()),("ts".to_owned(),"*.cts, *.mts, *.ts, *.tsx".to_owned()),("twig".to_owned(),"*.twig".to_owned()),("txt".to_owned(),"*.txt".to_owned()),("typescript".to_owned(),"*.cts, *.mts, *.ts, *.tsx".to_owned()),("typoscript".to_owned(),"*.ts, *.typoscript".to_owned()),("typst".to_owned(),"*.typ".to_owned()),("usd".to_owned(),"*.usd, *.usda, *.usdc".to_owned()),("v".to_owned(),"*.v, *.vsh".to_owned()),("vala".to_owned(),"*.vala".to_owned()),("vb".to_owned(),"*.vb".to_owned()),("vcl".to_owned(),"*.vcl".to_owned()),("verilog".to_owned(),"*.sv, *.svh, *.v, *.vh".to_owned()),("vhdl".to_owned(),"*.vhd, *.vhdl".to_owned()),("vim".to_owned(),"*.vim, .gvimrc, .vimrc, _gvimrc, _vimrc, gvimrc, vimrc".to_owned()),("vimscript".to_owned(),"*.vim, .gvimrc, .vimrc, _gvimrc, _vimrc, gvimrc, vimrc".to_owned()),("vue".to_owned(),"*.vue".to_owned()),("wasm".to_owned(),"*.wasm, *.wat".to_owned()),("webidl".to_owned(),"*.idl, *.webidl, *.widl".to_owned()),("wgsl".to_owned(),"*.wgsl".to_owned()),("wiki".to_owned(),"*.mediawiki, *.wiki".to_owned()),("xml".to_owned(),"*.dtd, *.rng, *.sch, *.xhtml, *.xjb, *.xml, *.xml.dist, *.xsd, *.xsl, *.xslt".to_owned()),("xz".to_owned(),"*.txz, *.xz".to_owned()),("yacc".to_owned(),"*.y".to_owned()),("yaml".to_owned(),"*.yaml, *.yml".to_owned()),("yang".to_owned(),"*.yang".to_owned()),("yml".to_owned(),"*.yaml, *.yml".to_owned()),("z".to_owned(),"*.Z".to_owned()),("zig".to_owned(),"*.zig".to_owned()),("zsh".to_owned(),"*.zsh, .zlogin, .zlogout, .zprofile, .zshenv, .zshrc, zlogin, zlogout, zprofile, zshenv, zshrc".to_owned()),("zstd".to_owned(),"*.zst, *.zstd".to_owned())]
}

// apps/bgrep/walk/types.blood:314
pub fn split_csv_globs(mut csv: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut i: usize = 0;
    while (i < (*csv).len()) {
        while (i < (*csv).len()) && (((csv).as_bytes()[i] == b' ') || ((csv).as_bytes()[i] == b','))
        {
            i += 1;
        }
        if (i >= (*csv).len()) {
            break;
        };
        let mut start: usize = i;
        while (i < (*csv).len()) && ((csv).as_bytes()[i] != b',') {
            i += 1;
        }
        let mut end: usize = i;
        while (end > start) && ((csv).as_bytes()[(end - 1)] == b' ') {
            end -= 1;
        }
        if (end > start) {
            (out).push((&(csv)[start..end]).to_owned());
        };
    }
    out.clone()
}

// apps/bgrep/walk/types.blood:330
pub fn type_defs_builtin() -> Vec<TypeDef> {
    let mut pairs: [(String, String); 249] = builtin_type_pairs();
    let mut out: Vec<TypeDef> = Vec::<TypeDef>::with_capacity(pairs.len());
    for i in 0..pairs.len() {
        let (name, globs) = (pairs)[i].clone();
        (out).push(TypeDef {
            name: (name).to_owned(),
            globs: split_csv_globs(&(globs)),
        });
    }
    out.clone()
}

// apps/bgrep/walk/types.blood:340
pub fn find_type_def(mut defs: &[TypeDef], mut name: &str) -> Option<usize> {
    for i in 0..defs.len() {
        if (((defs)[i]).name == name) {
            return Some(i);
        };
    }
    None
}

// apps/bgrep/walk/types.blood:347
pub fn is_valid_type_name(mut name: &str) -> bool {
    if ((*name).len() == 0) {
        return false;
    };
    for i in 0..(*name).len() {
        let mut c: u8 = (name).as_bytes()[i];
        let mut ok: bool = ((((((c >= b'a') && (c <= b'z')) || ((c >= b'A') && (c <= b'Z')))
            || ((c >= b'0') && (c <= b'9')))
            || (c == b'_'))
            || (c == b'-'));
        if !(ok) {
            return false;
        };
    }
    true
}

// apps/bgrep/walk/types.blood:359
pub fn type_defs_add(mut defs: &mut Vec<TypeDef>, mut raw: &str) -> Result<(), Fault> {
    Ok({
        let mut colon: usize = std_bytes_find_byte(&(raw), 0, (*raw).len(), b':');
        if ((colon == 0) || ((colon + 1) >= (*raw).len())) {
            return Err(usage_err(format!(
                "bgrep: invalid definition '{}' (format is type:glob, e.g., html:*.html)",
                raw
            )));
        };
        let mut name: String = (raw)[0..colon].to_owned();
        if !(is_valid_type_name(&(name))) {
            return Err(usage_err(format!(
                "bgrep: invalid type name '{}' in '{}'",
                name, raw
            )));
        };
        let mut spec: String = (raw)[(colon + 1)..(*raw).len()].to_owned();
        let mut to_add: Vec<String> = vec![];
        if (spec).starts_with("include:") {
            let mut targets: String = (spec)[8..spec.len()].to_owned();
            if (targets.len() == 0) {
                return Err(usage_err(format!(
                    "bgrep: invalid definition '{}' (empty include target)",
                    raw
                )));
            };
            let mut pos: usize = 0;
            {
                loop {
                    let mut comma: usize =
                        std_bytes_find_byte(&(targets), pos, targets.len(), b',');
                    let mut part: String = (targets)[pos..comma].to_owned();
                    if (part.len() == 0) {
                        return Err(usage_err(format!(
                            "bgrep: invalid definition '{}' (empty include target)",
                            raw
                        )));
                    };
                    match find_type_def(&((*defs).as_slice()), &(part)) {
                        Some(idx) => {
                            let mut cur: usize = 0;
                            while (cur < (((*defs)[idx]).globs).len()) {
                                (to_add).push(((((*defs)[idx]).globs)[cur]).to_owned());
                                cur += 1;
                            }
                        }
                        None => {
                            return Err(usage_err(format!(
                                "bgrep: unrecognized file type: {}",
                                part
                            )));
                        }
                    };
                    if (comma >= targets.len()) {
                        break;
                    };
                    pos = (comma + 1);
                }
            };
        } else {
            (validate_glob(&(spec)))?;
            (to_add).push((spec).to_owned());
        };
        match find_type_def(&((*defs).as_slice()), &(name)) {
            Some(idx) => {
                for g in (to_add).iter().cloned() {
                    (((*defs)[idx]).globs).push((g).to_owned());
                }
            }
            None => {
                (*defs).push(TypeDef {
                    name: (name).to_owned(),
                    globs: to_add.clone(),
                });
            }
        };
    })
}

// apps/bgrep/walk/types.blood:410
pub fn type_defs_clear(mut defs: &mut Vec<TypeDef>, mut name: &str) -> () {
    if let Some(idx) = (find_type_def(&((*defs).as_slice()), name)) {
        let mut _removed: bool = match (|| -> Result<_, NotFound> {
            Ok({
                let _ = (*defs).remove(idx);
                true
            })
        })() {
            Ok(value) => value,
            Err(NotFound {}) => false,
        };
    };
}

// apps/bgrep/walk/types.blood:416
pub fn is_simple_ext_glob(mut pat: &str) -> bool {
    if ((((*pat).len() < 3) || ((pat).as_bytes()[0] != b'*')) || ((pat).as_bytes()[1] != b'.')) {
        return false;
    };
    for i in 2..(*pat).len() {
        let mut c: u8 = (pat).as_bytes()[i];
        if (((((((((c == b'*') || (c == b'?')) || (c == b'[')) || (c == b']')) || (c == b'{'))
            || (c == b'}'))
            || (c == b'/'))
            || (c == b'.'))
            || (c == b'\\'))
        {
            return false;
        };
    }
    true
}

// apps/bgrep/walk/types.blood:427
pub fn add_type_glob_list(
    mut pats: &[String],
    mut exts: &mut Vec<String>,
    mut globs: &mut Vec<walk_Glob>,
    mut neg_globs: &mut Vec<walk_Glob>,
) -> () {
    for pat in (pats).iter().cloned() {
        if (pat.len() == 0) {
            continue;
        };
        if ((pat).as_bytes()[0] == b'!') {
            if (pat.len() > 1) {
                (*neg_globs).push(walk_Glob_parse(&((&(pat)[1..pat.len()]).to_owned())));
            };
        } else if is_simple_ext_glob(&(pat)) {
            (*exts).push((&(pat)[2..pat.len()]).to_owned());
        } else {
            (*globs).push(walk_Glob_parse(&(pat)));
        };
    }
}

// apps/bgrep/walk/types.blood:442
pub fn def_has_neg_glob(mut pats: &[String]) -> bool {
    for pat in (pats).iter().cloned() {
        if (pat.len() > 1) && ((pat).as_bytes()[0] == b'!') {
            return true;
        };
    }
    false
}

// apps/bgrep/walk/types.blood:449
pub fn push_type_rule(
    mut tf: &mut TypeFilter,
    mut include: bool,
    mut exts: Vec<String>,
    mut globs: Vec<walk_Glob>,
    mut neg_globs: Vec<walk_Glob>,
) -> () {
    if (((exts).len() > 0) || ((globs).len() > 0)) {
        ((*tf).rules).push(TypeRule {
            include: include,
            exts: exts.clone(),
            globs: globs.clone(),
            neg_globs: neg_globs.clone(),
        });
    };
}

// apps/bgrep/walk/types.blood:462
pub fn type_filter_add_from(
    mut defs: &[TypeDef],
    mut tf: &mut TypeFilter,
    mut name: &str,
    mut include: bool,
) -> Result<(), Fault> {
    Ok({
        let mut exts: Vec<String> = vec![];
        let mut globs: Vec<walk_Glob> = vec![];
        let mut neg_globs: Vec<walk_Glob> = vec![];
        if (name == "all") {
            for i in 0..defs.len() {
                let mut pats: &[String] = (((defs)[i]).globs).as_slice();
                if def_has_neg_glob(&(pats)) {
                    let mut d_exts: Vec<String> = vec![];
                    let mut d_globs: Vec<walk_Glob> = vec![];
                    let mut d_neg_globs: Vec<walk_Glob> = vec![];
                    add_type_glob_list(&(pats), &mut (d_exts), &mut (d_globs), &mut (d_neg_globs));
                    push_type_rule(
                        &mut (*tf),
                        include,
                        d_exts.clone(),
                        d_globs.clone(),
                        d_neg_globs.clone(),
                    );
                } else {
                    add_type_glob_list(&(pats), &mut (exts), &mut (globs), &mut (neg_globs));
                };
            }
            push_type_rule(
                &mut (*tf),
                include,
                exts.clone(),
                globs.clone(),
                neg_globs.clone(),
            );
        } else {
            let mut idx: usize = match find_type_def(&(defs), name) {
                Some(k) => k,
                None => {
                    return Err(usage_err(format!(
                        "bgrep: unrecognized file type: {}",
                        name
                    )));
                }
            };
            add_type_glob_list(
                &((((defs)[idx]).globs).as_slice()),
                &mut (exts),
                &mut (globs),
                &mut (neg_globs),
            );
            push_type_rule(
                &mut (*tf),
                include,
                exts.clone(),
                globs.clone(),
                neg_globs.clone(),
            );
        };
        if include {
            (*tf).has_inc = true;
        } else {
            (*tf).has_exc = true;
        };
    })
}

// apps/bgrep/walk/types.blood:496
pub fn format_type_list_from(mut defs: &[TypeDef]) -> String {
    let mut names: Vec<String> = Vec::<String>::with_capacity(defs.len());
    for d in (defs).iter().cloned() {
        (names).push((d.name).to_owned());
    }
    (names).sort();
    let mut out: String = String::with_capacity(4096);
    for i in 0..(names).len() {
        if (i > 0) {
            std_text_push_byte(&mut (out), 10u8);
        };
        let mut nm: String = (names)[i].clone();
        out.push_str(&(nm));
        out.push_str(": ");
        if let Some(idx) = (find_type_def(&(defs), &(nm))) {
            let mut gs: Vec<String> = Vec::<String>::with_capacity((((defs)[idx]).globs).len());
            for g in (((defs)[idx]).globs).iter().cloned() {
                (gs).push((g).to_owned());
            }
            (gs).sort();
            for k in 0..(gs).len() {
                if (k > 0) {
                    out.push_str(", ");
                };
                out.push_str(&((gs)[k]));
            }
        };
    }
    out.to_owned()
}

// apps/bgrep/walk/types.blood:520
pub fn format_type_list() -> String {
    let mut pairs: [(String, String); 249] = builtin_type_pairs();
    let mut out: String = String::with_capacity(4096);
    for i in 0..pairs.len() {
        if (i > 0) {
            std_text_push_byte(&mut (out), 10u8);
        };
        let (name, globs) = (pairs)[i].clone();
        out.push_str(&(name));
        out.push_str(": ");
        out.push_str(&(globs));
    }
    out.to_owned()
}

// apps/bgrep/walk/types.blood:533
pub fn matches_type_set_bytes(
    mut name: &[u8],
    mut dot: usize,
    mut exts: &[String],
    mut globs: &[walk_Glob],
    mut neg_globs: &[walk_Glob],
) -> bool {
    if (neg_globs.len() > 0) {
        let mut ns: String = String::from_utf8_lossy(name).into_owned();
        for i in 0..neg_globs.len() {
            if walk_Glob_matches(&((neg_globs)[i]), &(ns), walk_EntryKind::File) {
                return false;
            };
        }
    };
    if (exts.len() > 0) {
        if (dot > 0) && (dot < name.len()) {
            let mut elen: usize = (name.len() - dot);
            for i in 0..exts.len() {
                let mut e: String = (exts)[i].clone();
                if (e.len() == elen) {
                    let mut eq: bool = 'done: {
                        for k in 0..elen {
                            if ((name)[(dot + k)] != (e).as_bytes()[k]) {
                                break 'done false;
                            };
                        }
                        { true }
                    };
                    if eq {
                        return true;
                    };
                };
            }
        };
    };
    if (globs.len() > 0) {
        let mut ns: String = String::from_utf8_lossy(name).into_owned();
        for i in 0..globs.len() {
            if walk_Glob_matches(&((globs)[i]), &(ns), walk_EntryKind::File) {
                return true;
            };
        }
    };
    false
}

// apps/bgrep/walk/types.blood:568
#[inline]
pub fn type_filter_allows_bytes(mut tf: &TypeFilter, mut name: &[u8]) -> bool {
    if !((*tf).has_inc) && !((*tf).has_exc) {
        return true;
    };
    let mut dot: usize = name.len();
    while (dot > 0) && ((name)[(dot - 1)] != b'.') {
        dot -= 1;
    }
    let mut i: usize = ((*tf).rules).len();
    while (i > 0) {
        i -= 1;
        if matches_type_set_bytes(
            name,
            dot,
            &(((((*tf).rules)[i]).exts).as_slice()),
            &(((((*tf).rules)[i]).globs).as_slice()),
            &(((((*tf).rules)[i]).neg_globs).as_slice()),
        ) {
            return (((*tf).rules)[i]).include;
        };
    }
    !((*tf).has_inc)
}
