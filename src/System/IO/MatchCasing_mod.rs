use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+MatchCasing")]
cordl_type! {
    #[il2cpp("System.IO", "MatchCasing")]
    enum MatchCasing: i32 {
        CaseInsensitive = 2i32,
        CaseSensitive = 1i32,
        PlatformDefault = 0i32,
    }
}
