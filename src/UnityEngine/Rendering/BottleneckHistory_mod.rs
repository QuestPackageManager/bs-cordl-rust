use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BottleneckHistory")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BottleneckHistory", feature = "UnityEngine+Rendering+BottleneckHistory")]
    class BottleneckHistory: __il::Il2CppObject {
        fields {
            pub m_Bottlenecks: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::PerformanceBottleneck>>,
            pub Histogram: crate::UnityEngine::Rendering::BottleneckHistogram,
        }
        methods {
            inst fn AddBottleneckFromAveragedSample(frameHistorySampleAverage: crate::UnityEngine::Rendering::FrameTimeSample);
            inst fn Clear();
            inst fn ComputeHistogram();
            static fn DetermineBottleneck(s: crate::UnityEngine::Rendering::FrameTimeSample) -> crate::UnityEngine::Rendering::PerformanceBottleneck;
            inst fn DiscardOldSamples(historySize: i32);
            ctor fn New(initialCapacity: i32);
            inst fn _ctor(initialCapacity: i32) = ".ctor";
        }
    }
}
