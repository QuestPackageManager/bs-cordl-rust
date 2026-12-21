use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+ShaderPropertyAttributeFilter")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "ShaderPropertyAttributeFilter", feature = "BGLib+UnityExtension+ShaderPropertyAttributeFilter")]
    class ShaderPropertyAttributeFilter: __il::Il2CppObject {
        fields {
            pub propType: crate::BGLib::UnityExtension::ShaderPropertyAttributeFilter_PropType,
            pub nameFilter: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "BGLib+UnityExtension+ShaderPropertyAttributeFilter+PropType")]
            pub PropType = crate::BGLib::UnityExtension::ShaderPropertyAttributeFilter_PropType;
        }
        methods {
            ctor fn New(nameFilter: __il::Gc<__il::Il2CppString>, propType: crate::BGLib::UnityExtension::ShaderPropertyAttributeFilter_PropType);
            inst fn _ctor(nameFilter: __il::Gc<__il::Il2CppString>, propType: crate::BGLib::UnityExtension::ShaderPropertyAttributeFilter_PropType) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BGLib+UnityExtension+ShaderPropertyAttributeFilter+PropType")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "ShaderPropertyAttributeFilter/PropType")]
    enum ShaderPropertyAttributeFilter_PropType: i32 {
        Any = 0i32,
        Color = 1i32,
        Float = 3i32,
        Int = 6i32,
        Range = 4i32,
        Texture = 5i32,
        Vector = 2i32,
    }
}
