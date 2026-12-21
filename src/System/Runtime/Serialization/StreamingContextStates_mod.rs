use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+StreamingContextStates")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "StreamingContextStates")]
    enum StreamingContextStates: i32 {
        All = 255i32,
        Clone = 64i32,
        CrossAppDomain = 128i32,
        CrossMachine = 2i32,
        CrossProcess = 1i32,
        File = 4i32,
        Other = 32i32,
        Persistence = 8i32,
        Remoting = 16i32,
    }
}
