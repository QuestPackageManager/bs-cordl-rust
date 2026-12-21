use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+PingResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "PingResult", feature = "Oculus+Platform+Models+PingResult")]
    class PingResult: __il::Il2CppObject {
        fields {
            pub _ID_k__BackingField: u64,
            pub pingTimeUsec: crate::System::Nullable_1<u64>,
        }
        methods {
            ctor fn New(id: u64, pingTimeUsec: crate::System::Nullable_1<u64>);
            inst fn _ctor(id: u64, pingTimeUsec: crate::System::Nullable_1<u64>) = ".ctor";
            inst fn get_ID() -> u64;
            inst fn get_IsTimeout() -> bool;
            inst fn get_PingTimeUsec() -> u64;
            inst fn set_ID(value: u64);
        }
    }
}
