use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FontDefinition")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FontDefinition", feature = "UnityEngine+UIElements+FontDefinition")]
    struct FontDefinition {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::FontDefinition>,
        }
        fields {
            pub m_Font: __il::Gc<crate::UnityEngine::Font>,
            pub m_FontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+FontDefinition+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::FontDefinition_PropertyBag;
        }
        methods {
            inst fn Equals_FontDefinition0(other: crate::UnityEngine::UIElements::FontDefinition) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            static fn FromFont(f: __il::Gc<crate::UnityEngine::Font>) -> crate::UnityEngine::UIElements::FontDefinition;
            static fn FromObject(obj: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::UIElements::FontDefinition;
            static fn FromSDFFont(f: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>) -> crate::UnityEngine::UIElements::FontDefinition;
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsEmpty() -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_font() -> __il::Gc<crate::UnityEngine::Font>;
            inst fn get_fontAsset() -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>;
            static fn op_Equality(left: crate::UnityEngine::UIElements::FontDefinition, right: crate::UnityEngine::UIElements::FontDefinition) -> bool;
            static fn op_Inequality(left: crate::UnityEngine::UIElements::FontDefinition, right: crate::UnityEngine::UIElements::FontDefinition) -> bool;
            inst fn set_font(value: __il::Gc<crate::UnityEngine::Font>);
            inst fn set_fontAsset(value: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FontDefinition+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FontDefinition/PropertyBag", feature = "UnityEngine+UIElements+FontDefinition+PropertyBag")]
    class FontDefinition_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::FontDefinition> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+FontDefinition+PropertyBag+FontAssetProperty")]
            pub FontAssetProperty = crate::UnityEngine::UIElements::FontDefinition_PropertyBag_FontAssetProperty;
            #[cfg(feature = "UnityEngine+UIElements+FontDefinition+PropertyBag+FontProperty")]
            pub FontProperty = crate::UnityEngine::UIElements::FontDefinition_PropertyBag_FontProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FontDefinition+PropertyBag+FontAssetProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FontDefinition/PropertyBag/FontAssetProperty", feature = "UnityEngine+UIElements+FontDefinition+PropertyBag+FontAssetProperty")]
    class FontDefinition_PropertyBag_FontAssetProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::FontDefinition, __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::FontDefinition>) -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::FontDefinition>, value: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FontDefinition+PropertyBag+FontProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FontDefinition/PropertyBag/FontProperty", feature = "UnityEngine+UIElements+FontDefinition+PropertyBag+FontProperty")]
    class FontDefinition_PropertyBag_FontProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::FontDefinition, __il::Gc<crate::UnityEngine::Font>> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::FontDefinition>) -> __il::Gc<crate::UnityEngine::Font>;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::FontDefinition>, value: __il::Gc<crate::UnityEngine::Font>);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
