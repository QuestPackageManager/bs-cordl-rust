use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplayStats_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplayStats`1", feature = "UnityEngine+Rendering+DebugDisplayStats_1")]
    class DebugDisplayStats_1<TProfileId>: __il::Il2CppObject, contract = DebugDisplayStats_1_Methods {
        fields {
            pub m_AccumulatedTiming: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::Dictionary_2<TProfileId, __il::Gc<crate::UnityEngine::Rendering::DebugDisplayStats_1_AccumulatedTiming<TProfileId>>>>>>,
            pub m_TimeSinceLastAvgValue: f32,
            pub m_AccumulatedFrames: i32,
            pub m_HiddenProfileIds: __il::Gc<crate::System::Collections::Generic::HashSet_1<TProfileId>>,
            pub averageProfilerTimingsOverASecond: bool,
            pub hideEmptyScopes: bool,
        }
        consts {
            k_AccumulationTimeInSeconds: f32 = 1f32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+DebugDisplayStats_1+AccumulatedTiming")]
            pub AccumulatedTiming = crate::UnityEngine::Rendering::DebugDisplayStats_1_AccumulatedTiming<TProfileId>;
            #[cfg(feature = "UnityEngine+Rendering+DebugDisplayStats_1+DebugProfilingType")]
            pub DebugProfilingType = crate::UnityEngine::Rendering::DebugDisplayStats_1_DebugProfilingType<TProfileId>;
        }
        methods {
            inst fn BuildDetailedStatsList(title: __il::Gc<__il::Il2CppString>, samplers: __il::Gc<crate::System::Collections::Generic::List_1<TProfileId>>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            inst fn BuildProfilingSamplerWidgetList(samplers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TProfileId>>) -> __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>;
            abstract(5) fn DisableProfilingRecorders();
            abstract(4) fn EnableProfilingRecorders();
            inst fn GetProfilerIdsToDisplay() -> __il::Gc<crate::System::Collections::Generic::List_1<TProfileId>>;
            inst fn GetSamplerTiming(samplerId: TProfileId, sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>, _cordl_type: crate::UnityEngine::Rendering::DebugDisplayStats_1_DebugProfilingType<TProfileId>) -> f32;
            ctor fn New();
            abstract(6) fn RegisterDebugUI(list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>);
            abstract(7) fn Update();
            inst fn UpdateDetailedStats(samplers: __il::Gc<crate::System::Collections::Generic::List_1<TProfileId>>);
            inst fn UpdateListOfAveragedProfilerTimings(needUpdatingAverages: bool, samplers: __il::Gc<crate::System::Collections::Generic::List_1<TProfileId>>);
            inst fn _BuildProfilingSamplerWidgetList_g__CreateWidgetForSampler_19_0(samplerId: TProfileId, sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>, _cordl_type: crate::UnityEngine::Rendering::DebugDisplayStats_1_DebugProfilingType<TProfileId>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Value> = "<BuildProfilingSamplerWidgetList>g__CreateWidgetForSampler|19_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplayStats_1+AccumulatedTiming")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplayStats`1/AccumulatedTiming", feature = "UnityEngine+Rendering+DebugDisplayStats_1+AccumulatedTiming")]
    class DebugDisplayStats_1_AccumulatedTiming<TProfileId>: __il::Il2CppObject {
        fields {
            pub accumulatedValue: f32,
            pub lastAverage: f32,
        }
        methods {
            ctor fn New();
            inst fn UpdateLastAverage(frameCount: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplayStats_1+DebugProfilingType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplayStats`1/DebugProfilingType")]
    enum DebugDisplayStats_1_DebugProfilingType<TProfileId>: i32 {
        CPU = 0i32,
        GPU = 2i32,
        InlineCPU = 1i32,
    }
}
