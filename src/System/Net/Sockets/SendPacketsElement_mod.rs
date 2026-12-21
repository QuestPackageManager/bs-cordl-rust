use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+SendPacketsElement")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "SendPacketsElement", feature = "System+Net+Sockets+SendPacketsElement")]
    class SendPacketsElement: __il::Il2CppObject {
        fields {
            pub m_FilePath: __il::Gc<__il::Il2CppString>,
            pub m_Buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub m_Offset: i32,
            pub m_Count: i32,
            pub m_endOfPacket: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
