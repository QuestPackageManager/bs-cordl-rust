use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CompositeLightControllerSet")]
cordl_type! {
    #[il2cpp("", "CompositeLightControllerSet", feature = "CompositeLightControllerSet")]
    class CompositeLightControllerSet: __il::Il2CppObject {
        fields {
            pub _modification: __il::Gc<crate::GlobalNamespace::CompositeModification>,
            pub _lightControllerData: __il::Gc<crate::GlobalNamespace::CompositeLightControllerData>,
            pub _lightGroup: __il::Gc<crate::GlobalNamespace::LightGroup>,
            pub _displayName: __il::Gc<__il::Il2CppString>,
            pub _description: __il::Gc<__il::Il2CppString>,
            pub _editorName: __il::Gc<__il::Il2CppString>,
            pub _editorCategory: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_description() -> __il::Gc<__il::Il2CppString>;
            inst fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_editorCategory() -> __il::Gc<__il::Il2CppString>;
            inst fn get_editorName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_lightControllerData() -> __il::Gc<crate::GlobalNamespace::CompositeLightControllerData>;
            inst fn get_lightGroup() -> __il::Gc<crate::GlobalNamespace::LightGroup>;
            inst fn get_modification() -> __il::Gc<crate::GlobalNamespace::CompositeModification>;
        }
    }
}
