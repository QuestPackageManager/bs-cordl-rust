use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+BufferedReadStream")]
cordl_type! {
    #[il2cpp("System.Net", "BufferedReadStream", feature = "System+Net+BufferedReadStream")]
    class BufferedReadStream: crate::System::Net::WebReadStream {
        fields {
            pub readBuffer: __il::Gc<crate::System::Net::BufferOffsetSize>,
        }
        methods {
            ctor fn New(operation: __il::Gc<crate::System::Net::WebOperation>, innerStream: __il::Gc<crate::System::IO::Stream>, readBuffer: __il::Gc<crate::System::Net::BufferOffsetSize>);
            virtual(42) fn ProcessReadAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            inst fn TryReadFromBuffer(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, result: __il::ByRefMut<i32>) -> bool;
            inst fn _ctor(operation: __il::Gc<crate::System::Net::WebOperation>, innerStream: __il::Gc<crate::System::IO::Stream>, readBuffer: __il::Gc<crate::System::Net::BufferOffsetSize>) = ".ctor";
        }
    }
}
