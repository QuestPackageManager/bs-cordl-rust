use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FixedUpdateSmoothValue_1")]
cordl_type! {
    #[il2cpp("", "FixedUpdateSmoothValue`1", feature = "FixedUpdateSmoothValue_1")]
    class FixedUpdateSmoothValue_1<T>: __il::Il2CppObject, contract = FixedUpdateSmoothValue_1_Methods {
        fields {
            pub _currentSmoothedValue: T,
            pub _prevSmoothedValue: T,
            pub _smooth: f32,
        }
        methods {
            inst fn FixedUpdate(value: T);
            inst fn GetValue(interpolationFactor: f32) -> T;
            abstract(4) fn Interpolate(value0: T, value1: T, t: f32) -> T;
            ctor fn New(smooth: f32);
            inst fn SetStartValue(value: T);
            inst fn _ctor(smooth: f32) = ".ctor";
        }
    }
}
