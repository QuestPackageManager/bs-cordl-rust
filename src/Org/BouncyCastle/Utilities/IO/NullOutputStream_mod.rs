use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+IO+NullOutputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.IO", "NullOutputStream", feature = "Org+BouncyCastle+Utilities+IO+NullOutputStream")]
    class NullOutputStream: crate::Org::BouncyCastle::Utilities::IO::BaseOutputStream {
        methods {
            ctor fn New();
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            virtual(40) fn WriteByte(b: u8);
            inst fn _ctor() = ".ctor";
        }
    }
}
