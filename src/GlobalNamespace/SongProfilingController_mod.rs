use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongProfilingController")]
cordl_type! {
    #[il2cpp("", "SongProfilingController", feature = "SongProfilingController")]
    class SongProfilingController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _sceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>,
            pub _fps: __il::Gc<__il::Il2CppArray<i32>>,
            pub _previousTargetFps: i32,
            pub _didApplyTargetFps: bool,
        }
        consts {
            kLowFPSCountLimit: i32 = 110i32;
            kProfileFramesPerLog: i32 = 2000i32;
            kProfilerMaxUsedMemory: i32 = 268435456i32;
            kProfilingTargetFps: i32 = 90i32;
        }
        methods {
            inst fn CreateCaptureFolder(folderName: __il::Gc<__il::Il2CppString>);
            inst fn CreateLogPath(folder: __il::Gc<__il::Il2CppString>, startTime: f32) -> __il::Gc<__il::Il2CppString>;
            inst fn FinishProfiling();
            ctor fn New();
            inst fn OnDestroy();
            inst fn ProfileCoroutine(folderName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn SetupProfiler();
            inst fn Start();
            inst fn StartProfilingToFile(filePath: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
