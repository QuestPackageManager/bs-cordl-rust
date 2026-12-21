use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+WaitWhile")]
cordl_type! {
    #[il2cpp("UnityEngine", "WaitWhile", feature = "UnityEngine+WaitWhile")]
    class WaitWhile: crate::UnityEngine::CustomYieldInstruction {
        fields {
            pub m_Predicate: __il::Gc<crate::System::Func_1<bool>>,
            pub m_TimeoutCallback: __il::Gc<crate::System::Action>,
            pub m_TimeoutMode: crate::UnityEngine::WaitTimeoutMode,
            pub m_MaxExecutionTime: f64,
        }
        methods {
            inst fn GetTime() -> f64;
            ctor fn New(predicate: __il::Gc<crate::System::Func_1<bool>>);
            inst fn _ctor(predicate: __il::Gc<crate::System::Func_1<bool>>) = ".ctor";
            virtual(7) fn get_keepWaiting() -> bool;
        }
    }
}
