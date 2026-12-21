use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+IO+TeeOutputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.IO", "TeeOutputStream", feature = "Org+BouncyCastle+Utilities+IO+TeeOutputStream")]
    class TeeOutputStream: crate::Org::BouncyCastle::Utilities::IO::BaseOutputStream {
        fields {
            pub output: __il::Gc<crate::System::IO::Stream>,
            pub tee: __il::Gc<crate::System::IO::Stream>,
        }
        methods {
            virtual(21) fn Close();
            ctor fn New(output: __il::Gc<crate::System::IO::Stream>, tee: __il::Gc<crate::System::IO::Stream>);
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            virtual(40) fn WriteByte(b: u8);
            inst fn _ctor(output: __il::Gc<crate::System::IO::Stream>, tee: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
