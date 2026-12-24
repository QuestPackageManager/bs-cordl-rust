use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+ShaderPropertyIDAttribute")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "ShaderPropertyIDAttribute", feature = "BGLib+UnityExtension+ShaderPropertyIDAttribute")]
    class ShaderPropertyIDAttribute: crate::UnityEngine::PropertyAttribute, contract = ShaderPropertyIDAttribute_Methods {
        fields {
            pub filter: __il::Gc<crate::BGLib::UnityExtension::ShaderPropertyAttributeFilter>,
        }
        methods {
            abstract(7) fn GetTargetName() -> __il::Gc<__il::Il2CppString>;
            ctor fn New(nameFilter: __il::Gc<__il::Il2CppString>, filterPropType: crate::BGLib::UnityExtension::ShaderPropertyAttributeFilter_PropType);
            inst fn _ctor(nameFilter: __il::Gc<__il::Il2CppString>, filterPropType: crate::BGLib::UnityExtension::ShaderPropertyAttributeFilter_PropType) = ".ctor";
        }
    }
}
