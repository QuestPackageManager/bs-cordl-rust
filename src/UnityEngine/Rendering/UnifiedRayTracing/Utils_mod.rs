use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+Utils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "Utils", feature = "UnityEngine+Rendering+UnifiedRayTracing+Utils")]
    class Utils: __il::Il2CppObject {
        methods {
            static fn CheckArg(condition: bool, message: __il::Gc<__il::Il2CppString>);
            static fn CheckArgIsNotNull(obj: __il::Gc<__il::Il2CppObject>, argName: __il::Gc<__il::Il2CppString>);
            static fn CheckArgRange<T>(value: T, minIncluded: T, maxExcluded: T, argName: __il::Gc<__il::Il2CppString>);
            static fn Destroy(obj: __il::Gc<crate::UnityEngine::Object>);
        }
    }
}
