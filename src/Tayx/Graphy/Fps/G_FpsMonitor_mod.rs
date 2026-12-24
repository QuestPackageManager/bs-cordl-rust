use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+Fps+G_FpsMonitor")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.Fps", "G_FpsMonitor", feature = "Tayx+Graphy+Fps+G_FpsMonitor")]
    class G_FpsMonitor: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_fpsSamples: __il::Gc<__il::Il2CppArray<i16>>,
            pub m_fpsSamplesSorted: __il::Gc<__il::Il2CppArray<i16>>,
            pub m_fpsSamplesCapacity: i16,
            pub m_onePercentSamples: i16,
            pub m_zero1PercentSamples: i16,
            pub m_fpsSamplesCount: i16,
            pub m_indexSample: i16,
            pub m_unscaledDeltaTime: f32,
            pub _CurrentFPS_k__BackingField: i16,
            pub _AverageFPS_k__BackingField: i16,
            pub _OnePercentFPS_k__BackingField: i16,
            pub _Zero1PercentFps_k__BackingField: i16,
        }
        methods {
            inst fn Awake();
            inst fn Init();
            ctor fn New();
            inst fn Update();
            inst fn UpdateParameters();
            inst fn _ctor() = ".ctor";
            inst fn get_AverageFPS() -> i16;
            inst fn get_CurrentFPS() -> i16;
            inst fn get_OnePercentFPS() -> i16;
            inst fn get_Zero1PercentFps() -> i16;
            inst fn set_AverageFPS(value: i16);
            inst fn set_CurrentFPS(value: i16);
            inst fn set_OnePercentFPS(value: i16);
            inst fn set_Zero1PercentFps(value: i16);
        }
    }
}
