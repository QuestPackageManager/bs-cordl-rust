use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IValueField_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IValueField`1", feature = "UnityEngine+UIElements+IValueField_1")]
    interface IValueField_1<T>, contract = IValueField_1_Methods {
        methods {
            virtual(2) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: T);
            virtual(3) fn StartDragging();
            virtual(4) fn StopDragging();
            virtual(0) fn get_value() -> T;
            virtual(1) fn set_value(value: T);
        }
    }
}
