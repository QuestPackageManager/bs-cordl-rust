use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+CultureTypes")]
cordl_type! {
    #[il2cpp("System.Globalization", "CultureTypes")]
    enum CultureTypes: i32 {
        AllCultures = 7i32,
        FrameworkCultures = 64i32,
        InstalledWin32Cultures = 4i32,
        NeutralCultures = 1i32,
        ReplacementCultures = 16i32,
        SpecificCultures = 2i32,
        UserCustomCulture = 8i32,
        WindowsOnlyCultures = 32i32,
    }
}
