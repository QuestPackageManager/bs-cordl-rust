use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_DynamicFontAssetUtilities")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_DynamicFontAssetUtilities", feature = "TMPro+TMP_DynamicFontAssetUtilities")]
    class TMP_DynamicFontAssetUtilities: __il::Il2CppObject {
        fields {
            pub s_SystemFontLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u64, crate::TMPro::TMP_DynamicFontAssetUtilities_FontReference>>,
            pub s_SystemFontPaths: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub s_RegularStyleNameHashCode: u32,
        }
        types {
            #[cfg(feature = "TMPro+TMP_DynamicFontAssetUtilities+FontReference")]
            pub FontReference = crate::TMPro::TMP_DynamicFontAssetUtilities_FontReference;
        }
        methods {
            inst fn InitializeSystemFontReferenceCache();
            ctor fn New();
            inst fn TryGetSystemFontReferenceInternal(familyName: __il::Gc<__il::Il2CppString>, styleName: __il::Gc<__il::Il2CppString>, fontRef: __il::ByRefMut<crate::TMPro::TMP_DynamicFontAssetUtilities_FontReference>) -> bool;
            static fn TryGetSystemFontReference_ByRefMut0(familyName: __il::Gc<__il::Il2CppString>, fontRef: __il::ByRefMut<crate::TMPro::TMP_DynamicFontAssetUtilities_FontReference>) -> bool = "TryGetSystemFontReference";
            static fn TryGetSystemFontReference_Il2CppString_ByRefMut1(familyName: __il::Gc<__il::Il2CppString>, styleName: __il::Gc<__il::Il2CppString>, fontRef: __il::ByRefMut<crate::TMPro::TMP_DynamicFontAssetUtilities_FontReference>) -> bool = "TryGetSystemFontReference";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_DynamicFontAssetUtilities+FontReference")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_DynamicFontAssetUtilities/FontReference", feature = "TMPro+TMP_DynamicFontAssetUtilities+FontReference")]
    struct TMP_DynamicFontAssetUtilities_FontReference {
        fields {
            pub familyName: __il::Gc<__il::Il2CppString>,
            pub styleName: __il::Gc<__il::Il2CppString>,
            pub faceIndex: i32,
            pub filePath: __il::Gc<__il::Il2CppString>,
            pub hashCode: u64,
        }
        methods {
            inst fn _ctor(fontFilePath: __il::Gc<__il::Il2CppString>, faceNameAndStyle: __il::Gc<__il::Il2CppString>, index: i32) = ".ctor";
        }
    }
}
