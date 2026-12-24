use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FxBaseData")]
cordl_type! {
    #[il2cpp("", "FxBaseData", feature = "FxBaseData")]
    class FxBaseData: __il::Il2CppObject, contract = FxBaseData_Methods {
        fields {
            pub beat: f32,
            pub usePreviousEventValue: bool,
        }
        methods {
            ctor fn New(beat: f32, usePreviousEventValue: bool);
            inst fn _ctor(beat: f32, usePreviousEventValue: bool) = ".ctor";
        }
    }
}
