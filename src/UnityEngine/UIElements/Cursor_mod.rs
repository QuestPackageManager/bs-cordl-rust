use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Cursor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Cursor", feature = "UnityEngine+UIElements+Cursor")]
    struct Cursor {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::Cursor>,
        }
        fields {
            pub _texture_k__BackingField: __il::Gc<crate::UnityEngine::Texture2D>,
            pub _hotspot_k__BackingField: crate::UnityEngine::Vector2,
            pub _defaultCursorId_k__BackingField: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Cursor+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::Cursor_PropertyBag;
        }
        methods {
            inst fn Equals_Cursor1(other: crate::UnityEngine::UIElements::Cursor) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_defaultCursorId() -> i32;
            inst fn get_hotspot() -> crate::UnityEngine::Vector2;
            inst fn get_texture() -> __il::Gc<crate::UnityEngine::Texture2D>;
            static fn op_Equality(style1: crate::UnityEngine::UIElements::Cursor, style2: crate::UnityEngine::UIElements::Cursor) -> bool;
            inst fn set_defaultCursorId(value: i32);
            inst fn set_hotspot(value: crate::UnityEngine::Vector2);
            inst fn set_texture(value: __il::Gc<crate::UnityEngine::Texture2D>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Cursor+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Cursor/PropertyBag", feature = "UnityEngine+UIElements+Cursor+PropertyBag")]
    class Cursor_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::Cursor> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+Cursor+PropertyBag+DefaultCursorIdProperty")]
            pub DefaultCursorIdProperty = crate::UnityEngine::UIElements::Cursor_PropertyBag_DefaultCursorIdProperty;
            #[cfg(feature = "UnityEngine+UIElements+Cursor+PropertyBag+HotspotProperty")]
            pub HotspotProperty = crate::UnityEngine::UIElements::Cursor_PropertyBag_HotspotProperty;
            #[cfg(feature = "UnityEngine+UIElements+Cursor+PropertyBag+TextureProperty")]
            pub TextureProperty = crate::UnityEngine::UIElements::Cursor_PropertyBag_TextureProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Cursor+PropertyBag+DefaultCursorIdProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Cursor/PropertyBag/DefaultCursorIdProperty", feature = "UnityEngine+UIElements+Cursor+PropertyBag+DefaultCursorIdProperty")]
    class Cursor_PropertyBag_DefaultCursorIdProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Cursor, i32> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Cursor>) -> i32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Cursor>, value: i32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Cursor+PropertyBag+HotspotProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Cursor/PropertyBag/HotspotProperty", feature = "UnityEngine+UIElements+Cursor+PropertyBag+HotspotProperty")]
    class Cursor_PropertyBag_HotspotProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Cursor, crate::UnityEngine::Vector2> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Cursor>) -> crate::UnityEngine::Vector2;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Cursor>, value: crate::UnityEngine::Vector2);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Cursor+PropertyBag+TextureProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Cursor/PropertyBag/TextureProperty", feature = "UnityEngine+UIElements+Cursor+PropertyBag+TextureProperty")]
    class Cursor_PropertyBag_TextureProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Cursor, __il::Gc<crate::UnityEngine::Texture2D>> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Cursor>) -> __il::Gc<crate::UnityEngine::Texture2D>;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Cursor>, value: __il::Gc<crate::UnityEngine::Texture2D>);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
