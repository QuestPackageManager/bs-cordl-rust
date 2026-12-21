use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Barrier")]
cordl_type! {
    #[il2cpp("System.Threading", "Barrier", feature = "System+Threading+Barrier")]
    class Barrier: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_currentTotalCount: i32,
            pub m_currentPhase: i64,
            pub m_disposed: bool,
            pub m_oddEvent: __il::Gc<crate::System::Threading::ManualResetEventSlim>,
            pub m_evenEvent: __il::Gc<crate::System::Threading::ManualResetEventSlim>,
            pub m_ownerThreadContext: __il::Gc<crate::System::Threading::ExecutionContext>,
            pub m_postPhaseAction: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Threading::Barrier>>>,
            pub m_exception: __il::Gc<crate::System::Exception>,
            pub m_actionCallerID: i32,
        }
        methods {
            inst fn DiscontinuousWait(currentPhaseEvent: __il::Gc<crate::System::Threading::ManualResetEventSlim>, totalTimeout: i32, token: crate::System::Threading::CancellationToken, observedPhase: i64) -> bool;
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn FinishPhase(observedSense: bool);
            inst fn GetCurrentTotal(currentTotal: i32, current: __il::ByRefMut<i32>, total: __il::ByRefMut<i32>, sense: __il::ByRefMut<bool>);
            static fn InvokePostPhaseAction(obj: __il::Gc<__il::Il2CppObject>);
            ctor fn New_Action_1_1(participantCount: i32, postPhaseAction: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Threading::Barrier>>>);
            ctor fn New_i32_0(participantCount: i32);
            inst fn SetCurrentTotal(currentTotal: i32, current: i32, total: i32, sense: bool) -> bool;
            inst fn SetResetEvents(observedSense: bool);
            inst fn SignalAndWait_0() = "SignalAndWait";
            inst fn SignalAndWait_CancellationToken1(cancellationToken: crate::System::Threading::CancellationToken) = "SignalAndWait";
            inst fn SignalAndWait_i32_CancellationToken2(millisecondsTimeout: i32, cancellationToken: crate::System::Threading::CancellationToken) -> bool = "SignalAndWait";
            inst fn ThrowIfDisposed();
            inst fn WaitCurrentPhase(currentPhaseEvent: __il::Gc<crate::System::Threading::ManualResetEventSlim>, observedPhase: i64);
            inst fn _ctor_Action_1_1(participantCount: i32, postPhaseAction: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Threading::Barrier>>>) = ".ctor";
            inst fn _ctor_i32_0(participantCount: i32) = ".ctor";
            inst fn get_CurrentPhaseNumber() -> i64;
            inst fn set_CurrentPhaseNumber(value: i64);
        }
    }
}
