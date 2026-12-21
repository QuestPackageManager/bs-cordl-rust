use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ReceiveState")]
cordl_type! {
    #[il2cpp("System.Net", "ReceiveState", feature = "System+Net+ReceiveState")]
    class ReceiveState: __il::Il2CppObject {
        fields {
            pub Resp: __il::Gc<crate::System::Net::ResponseDescription>,
            pub ValidThrough: i32,
            pub Buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub Connection: __il::Gc<crate::System::Net::CommandStream>,
        }
        methods {
            ctor fn New(connection: __il::Gc<crate::System::Net::CommandStream>);
            inst fn _ctor(connection: __il::Gc<crate::System::Net::CommandStream>) = ".ctor";
        }
    }
}
