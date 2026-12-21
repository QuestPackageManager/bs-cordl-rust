use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+IO+MemoryInputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.IO", "MemoryInputStream", feature = "Org+BouncyCastle+Utilities+IO+MemoryInputStream")]
    class MemoryInputStream: crate::System::IO::MemoryStream {
        methods {
            ctor fn New(buffer: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(buffer: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_CanWrite() -> bool;
        }
    }
}
