use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialCapabilityComponentTypesEXT"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialCapabilityComponentTypesEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialCapabilityComponentTypesEXT")]
    struct XrSpatialCapabilityComponentTypesEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _componentTypeCapacityInput_k__BackingField: u32,
            pub _componentTypeCountOutput_k__BackingField: u32,
            pub _componentTypes_k__BackingField: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn _ctor_Il2CppObject_u32_Il2CppObject0(next: __il::Gc<__il::Il2CppObject>, componentTypeCapacityInput: u32, componentTypeCountOutput: u32, componentTypes: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_u32_Il2CppObject1(componentTypeCapacityInput: u32, componentTypeCountOutput: u32, componentTypes: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_componentTypeCapacityInput() -> u32;
            inst fn get_componentTypeCountOutput() -> u32;
            inst fn get_componentTypes() -> __il::Gc<__il::Il2CppObject>;
            static fn get_defaultValue() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityComponentTypesEXT;
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
            inst fn set_componentTypeCapacityInput(value: u32);
            inst fn set_componentTypeCountOutput(value: u32);
            inst fn set_componentTypes(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_next(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
