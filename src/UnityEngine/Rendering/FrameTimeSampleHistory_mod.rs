use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FrameTimeSampleHistory")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FrameTimeSampleHistory", feature = "UnityEngine+Rendering+FrameTimeSampleHistory")]
    class FrameTimeSampleHistory: __il::Il2CppObject {
        fields {
            pub m_Samples: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::FrameTimeSample>>,
            pub SampleAverage: crate::UnityEngine::Rendering::FrameTimeSample,
            pub SampleMin: crate::UnityEngine::Rendering::FrameTimeSample,
            pub SampleMax: crate::UnityEngine::Rendering::FrameTimeSample,
        }
        methods {
            inst fn Add(sample: crate::UnityEngine::Rendering::FrameTimeSample);
            inst fn Clear();
            inst fn ComputeAggregateValues();
            inst fn DiscardOldSamples(sampleHistorySize: i32);
            ctor fn New(initialCapacity: i32);
            static fn _ComputeAggregateValues_g__ForEachSampleMember_12_0(aggregate: __il::ByRefMut<crate::UnityEngine::Rendering::FrameTimeSample>, sample: crate::UnityEngine::Rendering::FrameTimeSample, func: __il::Gc<crate::System::Func_3<f32, f32, f32>>) = "<ComputeAggregateValues>g__ForEachSampleMember|12_0";
            inst fn _ctor(initialCapacity: i32) = ".ctor";
        }
    }
}
