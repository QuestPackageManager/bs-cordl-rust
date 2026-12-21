use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IntFxBaseData")]
cordl_type! {
    #[il2cpp("", "IntFxBaseData", feature = "IntFxBaseData")]
    class IntFxBaseData: crate::GlobalNamespace::FxBaseData {
        fields {
            pub value: i32,
        }
        methods {
            ctor fn New(beat: f32, usePreviousEventValue: bool, value: i32);
            inst fn _ctor(beat: f32, usePreviousEventValue: bool, value: i32) = ".ctor";
        }
    }
}
