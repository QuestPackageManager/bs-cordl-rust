use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+HierarchyIcons+HierarchyIconAttribute")]
cordl_type! {
    #[il2cpp("OculusStudios.HierarchyIcons", "HierarchyIconAttribute", feature = "OculusStudios+HierarchyIcons+HierarchyIconAttribute")]
    class HierarchyIconAttribute: crate::System::Attribute {
        fields {
            pub gameObjectTooltip: __il::Gc<__il::Il2CppString>,
            pub gameObjectIconPath: __il::Gc<__il::Il2CppString>,
            pub gameObjectIconTint: crate::UnityEngine::Color,
            pub parentTooltip: __il::Gc<__il::Il2CppString>,
            pub parentIconPath: __il::Gc<__il::Il2CppString>,
            pub parentIconTint: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New_Icon_Icon1(gameObjectTooltip: __il::Gc<__il::Il2CppString>, gameObjectIconPath: crate::OculusStudios::HierarchyIcons::Icon, gameObjectIconHex: __il::Gc<__il::Il2CppString>, parentTooltip: __il::Gc<__il::Il2CppString>, parentIconPath: crate::OculusStudios::HierarchyIcons::Icon, parentIconHex: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString0(gameObjectTooltip: __il::Gc<__il::Il2CppString>, gameObjectIconPath: __il::Gc<__il::Il2CppString>, gameObjectIconHex: __il::Gc<__il::Il2CppString>, parentTooltip: __il::Gc<__il::Il2CppString>, parentIconPath: __il::Gc<__il::Il2CppString>, parentIconHex: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Icon_Icon1(gameObjectTooltip: __il::Gc<__il::Il2CppString>, gameObjectIconPath: crate::OculusStudios::HierarchyIcons::Icon, gameObjectIconHex: __il::Gc<__il::Il2CppString>, parentTooltip: __il::Gc<__il::Il2CppString>, parentIconPath: crate::OculusStudios::HierarchyIcons::Icon, parentIconHex: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString0(gameObjectTooltip: __il::Gc<__il::Il2CppString>, gameObjectIconPath: __il::Gc<__il::Il2CppString>, gameObjectIconHex: __il::Gc<__il::Il2CppString>, parentTooltip: __il::Gc<__il::Il2CppString>, parentIconPath: __il::Gc<__il::Il2CppString>, parentIconHex: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
