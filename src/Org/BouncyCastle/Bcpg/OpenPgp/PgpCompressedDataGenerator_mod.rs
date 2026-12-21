use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpCompressedDataGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpCompressedDataGenerator", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpCompressedDataGenerator")]
    class PgpCompressedDataGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Bcpg::OpenPgp::IStreamGenerator,
        }
        fields {
            pub algorithm: crate::Org::BouncyCastle::Bcpg::CompressionAlgorithmTag,
            pub compression: i32,
            pub dOut: __il::Gc<crate::System::IO::Stream>,
            pub pkOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpCompressedDataGenerator+SafeCBZip2OutputStream")]
            pub SafeCBZip2OutputStream = crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpCompressedDataGenerator_SafeCBZip2OutputStream;
            #[cfg(feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpCompressedDataGenerator+SafeZOutputStream")]
            pub SafeZOutputStream = crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpCompressedDataGenerator_SafeZOutputStream;
        }
        methods {
            inst fn Close();
            ctor fn New_CompressionAlgorithmTag0(algorithm: crate::Org::BouncyCastle::Bcpg::CompressionAlgorithmTag);
            ctor fn New_i32_1(algorithm: crate::Org::BouncyCastle::Bcpg::CompressionAlgorithmTag, compression: i32);
            inst fn Open_Il2CppArray1(outStr: __il::Gc<crate::System::IO::Stream>, buffer: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn Open_Stream0(outStr: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn _ctor_CompressionAlgorithmTag0(algorithm: crate::Org::BouncyCastle::Bcpg::CompressionAlgorithmTag) = ".ctor";
            inst fn _ctor_i32_1(algorithm: crate::Org::BouncyCastle::Bcpg::CompressionAlgorithmTag, compression: i32) = ".ctor";
            inst fn doOpen();
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpCompressedDataGenerator+SafeCBZip2OutputStream"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpCompressedDataGenerator/SafeCBZip2OutputStream", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpCompressedDataGenerator+SafeCBZip2OutputStream")]
    class PgpCompressedDataGenerator_SafeCBZip2OutputStream: crate::Org::BouncyCastle::Apache::Bzip2::CBZip2OutputStream {
        methods {
            virtual(21) fn Close();
            ctor fn New(output: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor(output: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpCompressedDataGenerator+SafeZOutputStream"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpCompressedDataGenerator/SafeZOutputStream", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpCompressedDataGenerator+SafeZOutputStream")]
    class PgpCompressedDataGenerator_SafeZOutputStream: crate::Org::BouncyCastle::Utilities::Zlib::ZOutputStream {
        methods {
            virtual(21) fn Close();
            ctor fn New(output: __il::Gc<crate::System::IO::Stream>, level: i32, nowrap: bool);
            inst fn _ctor(output: __il::Gc<crate::System::IO::Stream>, level: i32, nowrap: bool) = ".ctor";
        }
    }
}
