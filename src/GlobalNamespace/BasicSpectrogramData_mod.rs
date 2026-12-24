use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BasicSpectrogramData")]
cordl_type! {
    #[il2cpp("", "BasicSpectrogramData", feature = "BasicSpectrogramData")]
    class BasicSpectrogramData: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _determinismConfig: __il::Gc<crate::GlobalNamespace::DeterminismConfig>,
            pub _timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>,
            pub _audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _instantChangeThreshold: f32,
            pub _hasData: bool,
            pub _hasProcessedData: bool,
            pub _samples: __il::Gc<__il::Il2CppArray<f32>>,
            pub _processedSamples: __il::Gc<crate::System::Collections::Generic::List_1<f32>>,
        }
        consts {
            kNumberOfSamples: i32 = 64i32;
        }
        methods {
            inst fn Awake();
            inst fn GetFakeSamples(samples: __il::Gc<__il::Il2CppArray<f32>>);
            inst fn LateUpdate();
            ctor fn New();
            inst fn ProcessSamples(sourceSamples: __il::Gc<__il::Il2CppArray<f32>>, processedSamples: __il::Gc<crate::System::Collections::Generic::List_1<f32>>);
            inst fn _ctor() = ".ctor";
            inst fn get_ProcessedSamples() -> __il::Gc<crate::System::Collections::Generic::List_1<f32>>;
            inst fn get_Samples() -> __il::Gc<__il::Il2CppArray<f32>>;
        }
    }
}
