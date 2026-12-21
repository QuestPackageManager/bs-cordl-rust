use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+LowLevel+FontReference")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.LowLevel", "FontReference", feature = "UnityEngine+TextCore+LowLevel+FontReference")]
    struct FontReference {
        fields {
            pub familyName: __il::Gc<__il::Il2CppString>,
            pub styleName: __il::Gc<__il::Il2CppString>,
            pub faceIndex: i32,
            pub filePath: __il::Gc<__il::Il2CppString>,
        }
    }
}
