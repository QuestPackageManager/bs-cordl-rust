use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+ShaderPropertyIDFromGameObjectAttribute")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "ShaderPropertyIDFromGameObjectAttribute", feature = "BGLib+UnityExtension+ShaderPropertyIDFromGameObjectAttribute")]
    class ShaderPropertyIDFromGameObjectAttribute: crate::BGLib::UnityExtension::ShaderPropertyIDAttribute {
        consts {
            kTargetName: &'static str = "GameObject";
        }
        methods {
            virtual(7) fn GetTargetName() -> __il::Gc<__il::Il2CppString>;
            ctor fn New(nameFilter: __il::Gc<__il::Il2CppString>, filterPropType: crate::BGLib::UnityExtension::ShaderPropertyAttributeFilter_PropType);
            inst fn _ctor(nameFilter: __il::Gc<__il::Il2CppString>, filterPropType: crate::BGLib::UnityExtension::ShaderPropertyAttributeFilter_PropType) = ".ctor";
        }
    }
}
