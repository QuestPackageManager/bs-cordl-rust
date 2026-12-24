use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TestSceneUsage")]
cordl_type! {
    #[il2cpp("", "TestSceneUsage", feature = "TestSceneUsage")]
    class TestSceneUsage: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _eyeGazeComponent: __il::Gc<crate::GlobalNamespace::OVREyeGaze>,
            pub _eyeGazePose: crate::UnityEngine::Pose,
            pub _eyeGazePosition: crate::UnityEngine::Vector3,
            pub _eyeGazeDirection: __il::Gc<crate::System::Tuple_2<crate::UnityEngine::Vector3, crate::UnityEngine::Vector3>>,
            pub _confidence: f32,
            pub drawingLineWidth: f32,
            pub passthroughEnabled: bool,
            pub previousPassthroughEnabled: bool,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn TogglePassthrough();
            static fn TogglePassthroughStatic();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
