use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+CancellationToken")]
cordl_type! {
    #[il2cpp("System.Threading", "CancellationToken", feature = "System+Threading+CancellationToken")]
    struct CancellationToken {
        fields {
            pub _source: __il::Gc<crate::System::Threading::CancellationTokenSource>,
        }
        methods {
            inst fn Equals_CancellationToken0(other: crate::System::Threading::CancellationToken) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn InternalRegisterWithoutEC(callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, state: __il::Gc<__il::Il2CppObject>) -> crate::System::Threading::CancellationTokenRegistration;
            inst fn Register_Action0(callback: __il::Gc<crate::System::Action>) -> crate::System::Threading::CancellationTokenRegistration = "Register";
            inst fn Register_Action_1_Il2CppObject1(callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, state: __il::Gc<__il::Il2CppObject>) -> crate::System::Threading::CancellationTokenRegistration = "Register";
            inst fn Register_Action_1_Il2CppObject__cordl_bool__cordl_bool2(callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, state: __il::Gc<__il::Il2CppObject>, useSynchronizationContext: bool, useExecutionContext: bool) -> crate::System::Threading::CancellationTokenRegistration = "Register";
            inst fn ThrowIfCancellationRequested();
            inst fn ThrowOperationCanceledException();
            inst fn _ctor_CancellationTokenSource0(source: __il::Gc<crate::System::Threading::CancellationTokenSource>) = ".ctor";
            inst fn _ctor__cordl_bool1(canceled: bool) = ".ctor";
            inst fn get_CanBeCanceled() -> bool;
            inst fn get_IsCancellationRequested() -> bool;
            static fn get_None() -> crate::System::Threading::CancellationToken;
            static fn op_Equality(left: crate::System::Threading::CancellationToken, right: crate::System::Threading::CancellationToken) -> bool;
            static fn op_Inequality(left: crate::System::Threading::CancellationToken, right: crate::System::Threading::CancellationToken) -> bool;
        }
    }
}
