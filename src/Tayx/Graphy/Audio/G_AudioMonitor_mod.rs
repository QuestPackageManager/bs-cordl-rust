use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+Audio+G_AudioMonitor")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.Audio", "G_AudioMonitor", feature = "Tayx+Graphy+Audio+G_AudioMonitor")]
    class G_AudioMonitor: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_graphyManager: __il::Gc<crate::Tayx::Graphy::GraphyManager>,
            pub m_audioListener: __il::Gc<crate::UnityEngine::AudioListener>,
            pub m_findAudioListenerInCameraIfNull: crate::Tayx::Graphy::GraphyManager_LookForAudioListener,
            pub m_FFTWindow: crate::UnityEngine::FFTWindow,
            pub m_spectrumSize: i32,
            pub _Spectrum_k__BackingField: __il::Gc<__il::Il2CppArray<f32>>,
            pub _SpectrumHighestValues_k__BackingField: __il::Gc<__il::Il2CppArray<f32>>,
            pub _MaxDB_k__BackingField: f32,
        }
        consts {
            m_refValue: f32 = 1f32;
        }
        methods {
            inst fn Awake();
            inst fn FindAudioListener() -> __il::Gc<crate::UnityEngine::AudioListener>;
            inst fn Init();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnSceneLoaded(scene: crate::UnityEngine::SceneManagement::Scene, loadSceneMode: crate::UnityEngine::SceneManagement::LoadSceneMode);
            inst fn Update();
            inst fn UpdateParameters();
            inst fn _ctor() = ".ctor";
            inst fn dBNormalized(db: f32) -> f32;
            inst fn get_MaxDB() -> f32;
            inst fn get_Spectrum() -> __il::Gc<__il::Il2CppArray<f32>>;
            inst fn get_SpectrumDataAvailable() -> bool;
            inst fn get_SpectrumHighestValues() -> __il::Gc<__il::Il2CppArray<f32>>;
            inst fn lin2dB(linear: f32) -> f32;
            inst fn set_MaxDB(value: f32);
            inst fn set_Spectrum(value: __il::Gc<__il::Il2CppArray<f32>>);
            inst fn set_SpectrumHighestValues(value: __il::Gc<__il::Il2CppArray<f32>>);
        }
    }
}
