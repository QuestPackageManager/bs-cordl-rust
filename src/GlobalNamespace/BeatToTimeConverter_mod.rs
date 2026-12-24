use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatToTimeConverter")]
cordl_type! {
    #[il2cpp("", "BeatToTimeConverter", feature = "BeatToTimeConverter")]
    class BeatToTimeConverter: __il::Il2CppObject, contract = BeatToTimeConverter_Methods {
        fields {
            pub _bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>,
        }
        methods {
            inst fn BeatToTime(beat: f32) -> f32;
            ctor fn New(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>);
            inst fn _ctor(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>) = ".ctor";
        }
    }
}
