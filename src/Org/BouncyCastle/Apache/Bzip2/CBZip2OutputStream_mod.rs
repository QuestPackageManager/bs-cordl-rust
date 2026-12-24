use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Apache+Bzip2+CBZip2OutputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Apache.Bzip2", "CBZip2OutputStream", feature = "Org+BouncyCastle+Apache+Bzip2+CBZip2OutputStream")]
    class CBZip2OutputStream: crate::System::IO::Stream {
        fields {
            pub finished: bool,
            pub last: i32,
            pub origPtr: i32,
            pub blockSize100k: i32,
            pub blockRandomised: bool,
            pub bytesOut: i32,
            pub bsBuff: i32,
            pub bsLive: i32,
            pub mCrc: __il::Gc<crate::Org::BouncyCastle::Apache::Bzip2::CRC>,
            pub inUse: __il::Gc<__il::Il2CppArray<bool>>,
            pub nInUse: i32,
            pub seqToUnseq: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub unseqToSeq: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub selector: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub selectorMtf: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub block: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub quadrant: __il::Gc<__il::Il2CppArray<i32>>,
            pub zptr: __il::Gc<__il::Il2CppArray<i32>>,
            pub szptr: __il::Gc<__il::Il2CppArray<i16>>,
            pub ftab: __il::Gc<__il::Il2CppArray<i32>>,
            pub nMTF: i32,
            pub mtfFreq: __il::Gc<__il::Il2CppArray<i32>>,
            pub workFactor: i32,
            pub workDone: i32,
            pub workLimit: i32,
            pub firstAttempt: bool,
            pub nBlocksRandomised: i32,
            pub currentChar: i32,
            pub runLength: i32,
            pub closed: bool,
            pub blockCRC: i32,
            pub combinedCRC: i32,
            pub allowableBlockSize: i32,
            pub bsStream: __il::Gc<crate::System::IO::Stream>,
            pub incs: __il::Gc<__il::Il2CppArray<i32>>,
        }
        consts {
            CLEARMASK: i32 = -2097153i32;
            DEPTH_THRESH: i32 = 10i32;
            GREATER_ICOST: i32 = 15i32;
            LESSER_ICOST: i32 = 0i32;
            QSORT_STACK_SIZE: i32 = 1000i32;
            SETMASK: i32 = 2097152i32;
            SMALL_THRESH: i32 = 20i32;
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Apache+Bzip2+CBZip2OutputStream+StackElem")]
            pub StackElem = crate::Org::BouncyCastle::Apache::Bzip2::CBZip2OutputStream_StackElem;
        }
        methods {
            inst fn AllocateCompressStructures();
            inst fn BsFinishedWithStream();
            inst fn BsPutIntVS(numBits: i32, c: i32);
            inst fn BsPutUChar(c: i32);
            inst fn BsPutint(u: i32);
            inst fn BsSetStream(f: __il::Gc<crate::System::IO::Stream>);
            inst fn BsW(n: i32, v: i32);
            virtual(21) fn Close();
            inst fn DoReversibleTransformation();
            inst fn EndBlock();
            inst fn EndCompression();
            inst fn Finish();
            virtual(23) fn Flush();
            inst fn FullGtU(i1: i32, i2: i32) -> bool;
            inst fn GenerateMTFValues();
            inst fn HbAssignCodes(code: __il::Gc<__il::Il2CppArray<i32>>, length: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, minLen: i32, maxLen: i32, alphaSize: i32);
            static fn HbMakeCodeLengths(len: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, freq: __il::Gc<__il::Il2CppArray<i32>>, alphaSize: i32, maxLen: i32);
            inst fn InitBlock();
            inst fn Initialize();
            inst fn MainSort();
            inst fn MakeMaps();
            inst fn Med3(a: __il::Il2CppChar, b: __il::Il2CppChar, c: __il::Il2CppChar) -> __il::Il2CppChar;
            inst fn MoveToFrontCodeAndSend();
            ctor fn New_Stream0(inStream: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_i32_1(inStream: __il::Gc<crate::System::IO::Stream>, inBlockSize: i32);
            static fn Panic();
            inst fn QSort3(loSt: i32, hiSt: i32, dSt: i32);
            inst fn RandomiseBlock();
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            inst fn SendMTFValues();
            virtual(34) fn SetLength(value: i64);
            inst fn SimpleSort(lo: i32, hi: i32, d: i32);
            inst fn Vswap(p1: i32, p2: i32, n: i32);
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            virtual(40) fn WriteByte(bv: u8);
            inst fn WriteRun();
            inst fn _ctor_Stream0(inStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_i32_1(inStream: __il::Gc<crate::System::IO::Stream>, inBlockSize: i32) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(14) fn set_Position(value: i64);
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Apache+Bzip2+CBZip2OutputStream+StackElem")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Apache.Bzip2", "CBZip2OutputStream/StackElem", feature = "Org+BouncyCastle+Apache+Bzip2+CBZip2OutputStream+StackElem")]
    class CBZip2OutputStream_StackElem: __il::Il2CppObject {
        fields {
            pub ll: i32,
            pub hh: i32,
            pub dd: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
