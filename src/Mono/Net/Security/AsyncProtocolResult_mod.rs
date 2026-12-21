use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+AsyncProtocolResult")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "AsyncProtocolResult", feature = "Mono+Net+Security+AsyncProtocolResult")]
    class AsyncProtocolResult: __il::Il2CppObject {
        fields {
            pub _UserResult_k__BackingField: i32,
            pub _Error_k__BackingField: __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>,
        }
        methods {
            ctor fn New_ExceptionDispatchInfo1(error: __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>);
            ctor fn New_i32_0(result: i32);
            inst fn _ctor_ExceptionDispatchInfo1(error: __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>) = ".ctor";
            inst fn _ctor_i32_0(result: i32) = ".ctor";
            inst fn get_Error() -> __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>;
            inst fn get_UserResult() -> i32;
        }
    }
}
