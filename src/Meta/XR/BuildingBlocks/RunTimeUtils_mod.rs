use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+BuildingBlocks+RunTimeUtils")]
cordl_type! {
    #[il2cpp("Meta.XR.BuildingBlocks", "RunTimeUtils", feature = "Meta+XR+BuildingBlocks+RunTimeUtils")]
    class RunTimeUtils: __il::Il2CppObject {
        methods {
            static fn GenerateRandomString(_cordl_size: i32, includeLowercase: bool, includeUppercase: bool, includeNumeric: bool, includeSpecial: bool) -> __il::Gc<__il::Il2CppString>;
            static fn GetInterfaceComponent<T>(monoBehaviour: __il::Gc<crate::UnityEngine::MonoBehaviour>) -> T;
        }
    }
}
