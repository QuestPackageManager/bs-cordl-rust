use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+TailoringInfo")]
cordl_type! {
    #[il2cpp("Mono.Globalization.Unicode", "TailoringInfo", feature = "Mono+Globalization+Unicode+TailoringInfo")]
    class TailoringInfo: __il::Il2CppObject {
        fields {
            pub LCID: i32,
            pub TailoringIndex: i32,
            pub TailoringCount: i32,
            pub FrenchSort: bool,
        }
        methods {
            ctor fn New(lcid: i32, tailoringIndex: i32, tailoringCount: i32, frenchSort: bool);
            inst fn _ctor(lcid: i32, tailoringIndex: i32, tailoringCount: i32, frenchSort: bool) = ".ctor";
        }
    }
}
