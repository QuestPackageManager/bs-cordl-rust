use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+Defines")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.ClientInterface", "Defines", feature = "OculusStudios+GraphQL+ClientInterface+Defines")]
    class Defines: __il::Il2CppObject {
        consts {
            BaseTimeoutMs: i32 = 8000i32;
            DebugBuildAdditionalTimeoutMs: i32 = 2000i32;
            DefaultTimeoutMs: i32 = 8000i32;
            DevServerTimeoutMs: i32 = 90000i32;
            MaxRequestTries: i32 = 3i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
