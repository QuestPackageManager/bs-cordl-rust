use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EssentialHelpers")]
cordl_type! {
    #[il2cpp("", "EssentialHelpers", feature = "EssentialHelpers")]
    class EssentialHelpers: __il::Il2CppObject {
        methods {
            static fn GetOrAddComponent<T>(go: __il::Gc<crate::UnityEngine::GameObject>) -> T;
            static fn SafeDestroy(obj: __il::Gc<crate::UnityEngine::Object>);
            static fn get_CurrentTimeStamp() -> f64;
        }
    }
}
