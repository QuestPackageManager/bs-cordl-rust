use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+ShaderPropertyIDFromPropertyAttribute")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "ShaderPropertyIDFromPropertyAttribute", feature = "BGLib+UnityExtension+ShaderPropertyIDFromPropertyAttribute")]
    class ShaderPropertyIDFromPropertyAttribute: crate::BGLib::UnityExtension::ShaderPropertyIDFromRendererAttribute {
        fields {
            pub nestedPropertyName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(7) fn GetTargetName() -> __il::Gc<__il::Il2CppString>;
            ctor fn New(propertyName: __il::Gc<__il::Il2CppString>, nestedPropertyName: __il::Gc<__il::Il2CppString>, nameFilter: __il::Gc<__il::Il2CppString>, filterPropType: crate::BGLib::UnityExtension::ShaderPropertyAttributeFilter_PropType);
            inst fn _ctor(propertyName: __il::Gc<__il::Il2CppString>, nestedPropertyName: __il::Gc<__il::Il2CppString>, nameFilter: __il::Gc<__il::Il2CppString>, filterPropType: crate::BGLib::UnityExtension::ShaderPropertyAttributeFilter_PropType) = ".ctor";
        }
    }
}
