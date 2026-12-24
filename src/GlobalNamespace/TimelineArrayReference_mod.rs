use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TimelineArrayReference")]
cordl_type! {
    #[il2cpp("", "TimelineArrayReference", feature = "TimelineArrayReference")]
    class TimelineArrayReference: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub arrayType: crate::GlobalNamespace::TimelineArrayReference_ArrayTypes,
            pub _tubeLightArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>>>,
            pub _canvasGroupArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::CanvasGroup>>>,
            pub _tmproArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::TMPro::TextMeshPro>>>,
            pub _transformArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _directionalLights: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::DirectionalLight>>>,
        }
        types {
            #[cfg(feature = "TimelineArrayReference+ArrayTypes")]
            pub ArrayTypes = crate::GlobalNamespace::TimelineArrayReference_ArrayTypes;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TimelineArrayReference+ArrayTypes")]
cordl_type! {
    #[il2cpp("", "TimelineArrayReference/ArrayTypes")]
    enum TimelineArrayReference_ArrayTypes: i32 {
        Canvas = 2i32,
        DirectionalLight = 4i32,
        TextMeshPro = 3i32,
        Transform = 1i32,
        TubeLight = 0i32,
    }
}
