use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Region")]
cordl_type! {
    #[il2cpp("", "Region")]
    enum Region: i32 {
        Europe = 2i32,
        Japan = 4i32,
        None = 0i32,
        NorthAndSouthAmerica = 1i32,
        Other = 5i32,
        SouthKorea = 3i32,
    }
}
