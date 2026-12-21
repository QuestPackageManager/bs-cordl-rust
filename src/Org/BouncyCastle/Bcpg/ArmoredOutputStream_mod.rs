use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+ArmoredOutputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "ArmoredOutputStream", feature = "Org+BouncyCastle+Bcpg+ArmoredOutputStream")]
    class ArmoredOutputStream: crate::Org::BouncyCastle::Utilities::IO::BaseOutputStream {
        fields {
            pub outStream: __il::Gc<crate::System::IO::Stream>,
            pub buf: __il::Gc<__il::Il2CppArray<i32>>,
            pub bufPtr: i32,
            pub crc: __il::Gc<crate::Org::BouncyCastle::Bcpg::Crc24>,
            pub chunkCount: i32,
            pub lastb: i32,
            pub start: bool,
            pub clearText: bool,
            pub newLine: bool,
            pub _cordl_type: __il::Gc<__il::Il2CppString>,
            pub headers: __il::Gc<crate::System::Collections::IDictionary>,
        }
        methods {
            inst fn AddHeader(name: __il::Gc<__il::Il2CppString>, val: __il::Gc<__il::Il2CppString>);
            inst fn BeginClearText(hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag);
            virtual(21) fn Close();
            inst fn DoClose();
            inst fn DoWrite(s: __il::Gc<__il::Il2CppString>);
            static fn Encode(outStream: __il::Gc<crate::System::IO::Stream>, data: __il::Gc<__il::Il2CppArray<i32>>, len: i32);
            inst fn EndClearText();
            ctor fn New_IDictionary1(outStream: __il::Gc<crate::System::IO::Stream>, headers: __il::Gc<crate::System::Collections::IDictionary>);
            ctor fn New_Stream0(outStream: __il::Gc<crate::System::IO::Stream>);
            inst fn ResetHeaders();
            inst fn SetHeader(name: __il::Gc<__il::Il2CppString>, val: __il::Gc<__il::Il2CppString>);
            virtual(40) fn WriteByte(b: u8);
            inst fn WriteHeaderEntry(name: __il::Gc<__il::Il2CppString>, v: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_IDictionary1(outStream: __il::Gc<crate::System::IO::Stream>, headers: __il::Gc<crate::System::Collections::IDictionary>) = ".ctor";
            inst fn _ctor_Stream0(outStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
