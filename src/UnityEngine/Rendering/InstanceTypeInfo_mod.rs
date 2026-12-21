use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceTypeInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceTypeInfo", feature = "UnityEngine+Rendering+InstanceTypeInfo")]
    class InstanceTypeInfo: __il::Il2CppObject {
        consts {
            kInstanceTypeBitCount: i32 = 1i32;
            kInstanceTypeMask: u32 = 1u32;
            kMaxInstanceTypesCount: i32 = 2i32;
        }
        methods {
            static fn FlattenChildInstanceTypes(instanceType: crate::UnityEngine::Rendering::InstanceType, instanceTypes: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceType>);
            static fn GetChildTypes(_cordl_type: crate::UnityEngine::Rendering::InstanceType) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::InstanceType>>;
            static fn GetMaxChildTypeRecursively(_cordl_type: crate::UnityEngine::Rendering::InstanceType) -> crate::UnityEngine::Rendering::InstanceType;
            static fn GetParentType(_cordl_type: crate::UnityEngine::Rendering::InstanceType) -> crate::UnityEngine::Rendering::InstanceType;
            static fn InitChildTypes();
            static fn InitParentTypes();
            static fn ValidateTypeRelationsAreCorrectlySorted();
        }
    }
}
