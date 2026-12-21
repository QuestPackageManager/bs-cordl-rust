use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusMetrics")]
cordl_type! {
    #[il2cpp("", "OculusMetrics", feature = "OculusMetrics")]
    class OculusMetrics: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _metrics: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _sample: __il::Gc<__il::Il2CppArray<f32>>,
            pub _samples: __il::Gc<crate::System::Collections::Generic::List_1<f32>>,
        }
        methods {
            inst fn CaptureFrame();
            inst fn Dispose();
            inst fn GenerateListReport() -> __il::Gc<__il::Il2CppString>;
            inst fn GenerateTableReport() -> __il::Gc<__il::Il2CppString>;
            ctor fn New(initialFrameCapacity: i32);
            static fn RecordMetrics(initialFrameCapacity: i32) -> __il::Gc<crate::GlobalNamespace::OculusMetrics>;
            inst fn _ctor(initialFrameCapacity: i32) = ".ctor";
        }
    }
}
