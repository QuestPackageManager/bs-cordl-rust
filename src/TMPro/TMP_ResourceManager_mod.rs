use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_ResourceManager")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_ResourceManager", feature = "TMPro+TMP_ResourceManager")]
    class TMP_ResourceManager: __il::Il2CppObject {
        types {
            #[cfg(feature = "TMPro+TMP_ResourceManager+FontAssetRef")]
            pub FontAssetRef = crate::TMPro::TMP_ResourceManager_FontAssetRef;
        }
        methods {
            static fn AddFontAsset(fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>);
            static fn ClearFontAssetGlyphCache();
            static fn GetTextSettings() -> __il::Gc<crate::TMPro::TMP_Settings>;
            ctor fn New();
            static fn RebuildFontAssetCache();
            static fn RemoveFontAsset(fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>);
            static fn TryGetFontAssetByFamilyName(familyNameHashCode: i32, styleNameHashCode: i32, fontAsset: __il::ByRefMut<__il::Gc<crate::TMPro::TMP_FontAsset>>) -> bool;
            static fn TryGetFontAssetByName(nameHashcode: i32, fontAsset: __il::ByRefMut<__il::Gc<crate::TMPro::TMP_FontAsset>>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_ResourceManager+FontAssetRef")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_ResourceManager/FontAssetRef", feature = "TMPro+TMP_ResourceManager+FontAssetRef")]
    struct TMP_ResourceManager_FontAssetRef {
        fields {
            pub nameHashCode: i32,
            pub familyNameHashCode: i32,
            pub styleNameHashCode: i32,
            pub familyNameAndStyleHashCode: i64,
            pub fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>,
        }
        methods {
            inst fn _ctor(nameHashCode: i32, familyNameHashCode: i32, styleNameHashCode: i32, fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>) = ".ctor";
        }
    }
}
