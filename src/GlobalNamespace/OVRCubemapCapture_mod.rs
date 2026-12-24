use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRCubemapCapture")]
cordl_type! {
    #[il2cpp("", "OVRCubemapCapture", feature = "OVRCubemapCapture")]
    class OVRCubemapCapture: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub autoTriggerAfterLaunch: bool,
            pub autoTriggerDelay: f32,
            pub autoTriggerElapse: f32,
            pub triggeredByKey: crate::UnityEngine::KeyCode,
            pub pathName: __il::Gc<__il::Il2CppString>,
            pub cubemapSize: i32,
        }
        methods {
            ctor fn New();
            static fn RenderIntoCubemap(ownerCamera: __il::Gc<crate::UnityEngine::Camera>, outCubemap: __il::Gc<crate::UnityEngine::Cubemap>);
            static fn SaveCubemapCapture(cubemap: __il::Gc<crate::UnityEngine::Cubemap>, pathName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn TriggerCubemapCapture(capturePos: crate::UnityEngine::Vector3, cubemapSize: i32, pathName: __il::Gc<__il::Il2CppString>);
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
