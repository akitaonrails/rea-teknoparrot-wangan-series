//! MT3 and 3DX+'s effect shaders on graphics that aren't NVIDIA's.
//!
//! The N2 games load precompiled Cg programs from `data/shader/*.fp` and
//! `*.vp`. The dumps' copies were built for NVIDIA (`-profile fp40` /
//! `vp40`: `OPTION NV_fragment_program2`, `NV_vertex_program3`), which Mesa
//! refuses ("invalid ARB fragment program option"; Mesa's ARB program
//! parser is shared by radeonsi, iris and llvmpipe). WanganArcadeLoader's
//! own `start.sh` rebuilds every program from the dump's `.cg` source with
//! `cgc -profile arbfp1 … -entry p_main` / `arbvp1 … -entry v_main`; the
//! launcher does the same into the runtime (never into the dump) with the
//! `cgc` its Linux package bundles (NVIDIA Cg Toolkit 3.1), or an installed
//! one. docs/RUNTIME_NOTES.md, "N2 effect shaders on Mesa".

/// The shader folder, relative to the game folder and the runtime.
pub const DIR: &str = "data/shader";

/// What the session log says when programs still need rebuilding and
/// there is no `cgc`: neither the package's `components/cg/cgc` nor one
/// on PATH (a build from source, or a package missing its components).
pub const NO_CGC: &str = "shaders: cgc not found (components/cg/cgc or PATH), the game's effect shaders stay NVIDIA-only";

/// One `cgc` run: `source` (a `.cg` file name) into `out` (a file name in
/// the runtime's shader folder).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub source: String,
    pub out: String,
    pub profile: &'static str,
    pub entry: &'static str,
}

impl Job {
    /// `cgc`'s arguments, as the loader's `start.sh` passes them.
    pub fn args(&self, source: &str, out: &str) -> Vec<String> {
        [
            "-profile",
            self.profile,
            source,
            "-entry",
            self.entry,
            "-o",
            out,
        ]
        .map(String::from)
        .into()
    }
}

/// The runs that rebuild every program of the `.cg` files among `names`
/// (the dump's shader folder), sorted.
pub fn jobs(names: &[String]) -> Vec<Job> {
    let mut stems: Vec<&str> = names
        .iter()
        .filter_map(|n| n.strip_suffix(".cg"))
        .filter(|s| !s.is_empty())
        .collect();
    stems.sort_unstable();
    stems.dedup();
    stems
        .into_iter()
        .flat_map(|s| {
            [("fp", "arbfp1", "p_main"), ("vp", "arbvp1", "v_main")].map(|(ext, profile, entry)| {
                Job {
                    source: format!("{s}.cg"),
                    out: format!("{s}.{ext}"),
                    profile,
                    entry,
                }
            })
        })
        .collect()
}

/// True for an ARB program any OpenGL driver takes: no NVIDIA option.
pub fn portable(program: &[u8]) -> bool {
    program.starts_with(b"!!ARB")
        && !program
            .windows(b"OPTION NV_".len())
            .any(|w| w == b"OPTION NV_")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cg_source_gives_a_fragment_and_a_vertex_program() {
        let names: Vec<String> = ["glow.cg", "glow.fp", "glow.vp", "blur.cg", "yuv.cg", ".cg"]
            .map(String::from)
            .into();
        let jobs = jobs(&names);
        let outs: Vec<&str> = jobs.iter().map(|j| j.out.as_str()).collect();
        assert_eq!(
            outs,
            [
                "blur.fp", "blur.vp", "glow.fp", "glow.vp", "yuv.fp", "yuv.vp"
            ]
        );
        assert_eq!(
            jobs[2].args("/d/glow.cg", "/r/.glow.fp.tmp").join(" "),
            "-profile arbfp1 /d/glow.cg -entry p_main -o /r/.glow.fp.tmp"
        );
        assert_eq!(
            jobs[3].args("/d/glow.cg", "/r/.glow.vp.tmp").join(" "),
            "-profile arbvp1 /d/glow.cg -entry v_main -o /r/.glow.vp.tmp"
        );
    }

    #[test]
    fn nvidia_programs_are_not_portable() {
        // the first lines of the 3DX+ dump's glow.fp / glow.vp
        assert!(!portable(
            b"!!ARBfp1.0\nOPTION NV_fragment_program2;\n# cgc version 1.5.0008\n"
        ));
        assert!(!portable(b"!!ARBvp1.0\nOPTION NV_vertex_program3;\n"));
        assert!(portable(b"!!ARBfp1.0\n# cgc version 3.1.0013\nTEX R0, fragment.texcoord[0], texture[0], 2D;\nEND\n"));
        assert!(!portable(b""));
        assert!(!portable(b"(0) : fatal error C9999"));
    }
}
