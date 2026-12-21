use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+IO+MemoryOutputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.IO", "MemoryOutputStream", feature = "Org+BouncyCastle+Utilities+IO+MemoryOutputStream")]
    class MemoryOutputStream: crate::System::IO::MemoryStream {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_CanRead() -> bool;
        }
    }
}
