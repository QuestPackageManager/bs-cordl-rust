use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+LazyHelper")]
cordl_type! {
    #[il2cpp("System", "LazyHelper", feature = "System+LazyHelper")]
    class LazyHelper: __il::Il2CppObject {
        fields {
            pub _State_k__BackingField: crate::System::LazyState,
            pub _exceptionDispatch: __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>,
        }
        methods {
            static fn Create(mode: crate::System::Threading::LazyThreadSafetyMode, useDefaultConstructor: bool) -> __il::Gc<crate::System::LazyHelper>;
            static fn CreateViaDefaultConstructor(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetModeFromIsThreadSafe(isThreadSafe: bool) -> crate::System::Threading::LazyThreadSafetyMode;
            ctor fn New_LazyState0(state: crate::System::LazyState);
            ctor fn New_LazyThreadSafetyMode_Exception1(mode: crate::System::Threading::LazyThreadSafetyMode, exception: __il::Gc<crate::System::Exception>);
            inst fn ThrowException();
            inst fn _ctor_LazyState0(state: crate::System::LazyState) = ".ctor";
            inst fn _ctor_LazyThreadSafetyMode_Exception1(mode: crate::System::Threading::LazyThreadSafetyMode, exception: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn get_State() -> crate::System::LazyState;
        }
    }
}
