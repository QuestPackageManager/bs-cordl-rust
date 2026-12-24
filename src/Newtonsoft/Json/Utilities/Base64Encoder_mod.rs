use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+Base64Encoder")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "Base64Encoder", feature = "Newtonsoft+Json+Utilities+Base64Encoder")]
    class Base64Encoder: __il::Il2CppObject {
        fields {
            pub _charsLine: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub _writer: __il::Gc<crate::System::IO::TextWriter>,
            pub _leftOverBytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub _leftOverBytesCount: i32,
        }
        consts {
            Base64LineSize: i32 = 76i32;
            LineSizeInBytes: i32 = 57i32;
        }
        methods {
            inst fn Encode(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            inst fn EncodeAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn Flush();
            inst fn FlushAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn FulfillFromLeftover(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: __il::ByRefMut<i32>) -> bool;
            ctor fn New(writer: __il::Gc<crate::System::IO::TextWriter>);
            inst fn StoreLeftOverBytes(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: __il::ByRefMut<i32>);
            inst fn ValidateEncode(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            inst fn WriteChars(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32);
            inst fn WriteCharsAsync(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor(writer: __il::Gc<crate::System::IO::TextWriter>) = ".ctor";
        }
    }
}
