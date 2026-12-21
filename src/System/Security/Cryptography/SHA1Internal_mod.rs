use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+SHA1Internal")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "SHA1Internal", feature = "System+Security+Cryptography+SHA1Internal")]
    class SHA1Internal: __il::Il2CppObject {
        fields {
            pub _H: __il::Gc<__il::Il2CppArray<u32>>,
            pub count: u64,
            pub _ProcessingBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _ProcessingBufferCount: i32,
            pub buff: __il::Gc<__il::Il2CppArray<u32>>,
        }
        methods {
            inst fn AddLength(length: u64, buffer: __il::Gc<__il::Il2CppArray<u8>>, position: i32);
            static fn FillBuff(buff: __il::Gc<__il::Il2CppArray<u32>>);
            inst fn HashCore(rgb: __il::Gc<__il::Il2CppArray<u8>>, ibStart: i32, cbSize: i32);
            inst fn HashFinal() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn InitialiseBuff(buff: __il::Gc<__il::Il2CppArray<u32>>, input: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: u32);
            inst fn Initialize();
            ctor fn New();
            inst fn ProcessBlock(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: u32);
            inst fn ProcessFinalBlock(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
