use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatToTimeAndRotationConverter")]
cordl_type! {
    #[il2cpp("", "BeatToTimeAndRotationConverter", feature = "BeatToTimeAndRotationConverter")]
    class BeatToTimeAndRotationConverter: crate::GlobalNamespace::BeatToTimeConverter, contract = BeatToTimeAndRotationConverter_Methods {
        fields {
            pub _rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>,
        }
        methods {
            inst fn BeatToRotation(beat: f32) -> i32;
            ctor fn New(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>);
            inst fn _ctor(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>) = ".ctor";
        }
    }
}
