use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialContextCreateInfoEXT")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialContextCreateInfoEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialContextCreateInfoEXT")]
    struct XrSpatialContextCreateInfoEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _capabilityConfigCount_k__BackingField: u32,
            pub _capabilityConfigs_k__BackingField: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn _ctor_Il2CppObject_NativeArray_1_2(next: __il::Gc<__il::Il2CppObject>, capabilityConfigs: crate::Unity::Collections::NativeArray_1<crate::System::IntPtr>) = ".ctor";
            inst fn _ctor_Il2CppObject_NativeArray_1_ReadOnly4(next: __il::Gc<__il::Il2CppObject>, capabilityConfigs: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::System::IntPtr>) = ".ctor";
            inst fn _ctor_Il2CppObject_u32_Il2CppObject0(next: __il::Gc<__il::Il2CppObject>, capabilityConfigCount: u32, capabilityConfigs: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_NativeArray_1_3(capabilityConfigs: crate::Unity::Collections::NativeArray_1<crate::System::IntPtr>) = ".ctor";
            inst fn _ctor_NativeArray_1_ReadOnly5(capabilityConfigs: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::System::IntPtr>) = ".ctor";
            inst fn _ctor_u32_Il2CppObject1(capabilityConfigCount: u32, capabilityConfigs: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_capabilityConfigCount() -> u32;
            inst fn get_capabilityConfigs() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
        }
    }
}
