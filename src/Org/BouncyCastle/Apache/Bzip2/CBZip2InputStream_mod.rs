use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Apache+Bzip2+CBZip2InputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Apache.Bzip2", "CBZip2InputStream", feature = "Org+BouncyCastle+Apache+Bzip2+CBZip2InputStream")]
    class CBZip2InputStream: crate::System::IO::Stream {
        fields {
            pub last: i32,
            pub origPtr: i32,
            pub blockSize100k: i32,
            pub blockRandomised: bool,
            pub bsBuff: i32,
            pub bsLive: i32,
            pub mCrc: __il::Gc<crate::Org::BouncyCastle::Apache::Bzip2::CRC>,
            pub inUse: __il::Gc<__il::Il2CppArray<bool>>,
            pub nInUse: i32,
            pub seqToUnseq: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub unseqToSeq: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub selector: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub selectorMtf: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub tt: __il::Gc<__il::Il2CppArray<i32>>,
            pub ll8: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub unzftab: __il::Gc<__il::Il2CppArray<i32>>,
            pub limit: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<i32>>>>,
            pub basev: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<i32>>>>,
            pub perm: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<i32>>>>,
            pub minLens: __il::Gc<__il::Il2CppArray<i32>>,
            pub bsStream: __il::Gc<crate::System::IO::Stream>,
            pub streamEnd: bool,
            pub currentChar: i32,
            pub currentState: i32,
            pub storedBlockCRC: i32,
            pub storedCombinedCRC: i32,
            pub computedBlockCRC: i32,
            pub computedCombinedCRC: i32,
            pub i2: i32,
            pub count: i32,
            pub chPrev: i32,
            pub ch2: i32,
            pub i: i32,
            pub tPos: i32,
            pub rNToGo: i32,
            pub rTPos: i32,
            pub j2: i32,
            pub z: __il::Il2CppChar,
        }
        consts {
            NO_RAND_PART_A_STATE: i32 = 5i32;
            NO_RAND_PART_B_STATE: i32 = 6i32;
            NO_RAND_PART_C_STATE: i32 = 7i32;
            RAND_PART_A_STATE: i32 = 2i32;
            RAND_PART_B_STATE: i32 = 3i32;
            RAND_PART_C_STATE: i32 = 4i32;
            START_BLOCK_STATE: i32 = 1i32;
        }
        methods {
            static fn BadBlockHeader();
            static fn BlockOverrun();
            inst fn BsFinishedWithStream();
            inst fn BsGetInt32() -> i32;
            inst fn BsGetIntVS(numBits: i32) -> i32;
            inst fn BsGetUChar() -> __il::Il2CppChar;
            inst fn BsGetint() -> i32;
            inst fn BsR(n: i32) -> i32;
            inst fn BsSetStream(f: __il::Gc<crate::System::IO::Stream>);
            static fn Cadvise();
            inst fn Complete();
            static fn CompressedStreamEOF();
            static fn CrcError();
            inst fn EndBlock();
            virtual(23) fn Flush();
            inst fn GetAndMoveToFrontDecode();
            inst fn HbCreateDecodeTables(limit: __il::Gc<__il::Il2CppArray<i32>>, basev: __il::Gc<__il::Il2CppArray<i32>>, perm: __il::Gc<__il::Il2CppArray<i32>>, length: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, minLen: i32, maxLen: i32, alphaSize: i32);
            inst fn InitBlock();
            static fn InitCharArray(n1: i32, n2: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<__il::Il2CppChar>>>>;
            static fn InitIntArray(n1: i32, n2: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<i32>>>>;
            inst fn Initialize();
            inst fn MakeMaps();
            ctor fn New(zStream: __il::Gc<crate::System::IO::Stream>);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(37) fn ReadByte() -> i32;
            inst fn RecvDecodingTables();
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            inst fn SetDecompressStructureSizes(newSize100k: i32);
            virtual(34) fn SetLength(value: i64);
            inst fn SetupBlock();
            inst fn SetupNoRandPartA();
            inst fn SetupNoRandPartB();
            inst fn SetupNoRandPartC();
            inst fn SetupRandPartA();
            inst fn SetupRandPartB();
            inst fn SetupRandPartC();
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            inst fn _ctor(zStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(14) fn set_Position(value: i64);
        }
    }
}
