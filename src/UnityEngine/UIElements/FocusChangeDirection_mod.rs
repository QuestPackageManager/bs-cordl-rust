use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FocusChangeDirection")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FocusChangeDirection", feature = "UnityEngine+UIElements+FocusChangeDirection")]
    class FocusChangeDirection: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Value: i32,
        }
        methods {
            virtual(6) fn ApplyTo(focusController: __il::Gc<crate::UnityEngine::UIElements::FocusController>, f: __il::Gc<crate::UnityEngine::UIElements::Focusable>);
            virtual(5) fn Dispose();
            ctor fn New(value: i32);
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn _ctor(value: i32) = ".ctor";
            static fn get_lastValue() -> __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>;
            static fn get_none() -> __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>;
            static fn get_unspecified() -> __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>;
            static fn op_Implicit(fcd: __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>) -> i32;
        }
    }
}
