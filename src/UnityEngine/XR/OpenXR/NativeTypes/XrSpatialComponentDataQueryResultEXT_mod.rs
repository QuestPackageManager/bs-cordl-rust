use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialComponentDataQueryResultEXT"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialComponentDataQueryResultEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialComponentDataQueryResultEXT")]
    struct XrSpatialComponentDataQueryResultEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _entityIdCapacityInput_k__BackingField: u32,
            pub _entityIdCountOutput_k__BackingField: u32,
            pub _entityIds_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _entityStateCapacityInput_k__BackingField: u32,
            pub _entityStateCountOutput_k__BackingField: u32,
            pub _entityStates_k__BackingField: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn SetEntityIds(ids: crate::Unity::Collections::NativeArray_1<u64>);
            inst fn SetEntityStates(states: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialEntityTrackingStateEXT>);
            inst fn _ctor_Il2CppObject2(next: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_Il2CppObject_u32_u32_Il2CppObject_u32_u32_Il2CppObject0(next: __il::Gc<__il::Il2CppObject>, entityIdCapacityInput: u32, entityIdCountOutput: u32, entityIds: __il::Gc<__il::Il2CppObject>, entityStateCapacityInput: u32, entityStateCountOutput: u32, entityStates: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_u32_u32_Il2CppObject_u32_u32_Il2CppObject1(entityIdCapacityInput: u32, entityIdCountOutput: u32, entityIds: __il::Gc<__il::Il2CppObject>, entityStateCapacityInput: u32, entityStateCountOutput: u32, entityStates: __il::Gc<__il::Il2CppObject>) = ".ctor";
            static fn get_defaultValue() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentDataQueryResultEXT;
            inst fn get_entityIdCapacityInput() -> u32;
            inst fn get_entityIdCountOutput() -> u32;
            inst fn get_entityIds() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_entityStateCapacityInput() -> u32;
            inst fn get_entityStateCountOutput() -> u32;
            inst fn get_entityStates() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
            inst fn set_entityIdCapacityInput(value: u32);
            inst fn set_entityIdCountOutput(value: u32);
            inst fn set_entityIds(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_entityStateCapacityInput(value: u32);
            inst fn set_entityStateCountOutput(value: u32);
            inst fn set_entityStates(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_next(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
