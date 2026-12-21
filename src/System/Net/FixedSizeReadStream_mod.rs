use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+FixedSizeReadStream")]
cordl_type! {
    #[il2cpp("System.Net", "FixedSizeReadStream", feature = "System+Net+FixedSizeReadStream")]
    class FixedSizeReadStream: crate::System::Net::WebReadStream {
        fields {
            pub _ContentLength_k__BackingField: i64,
            pub position: i64,
        }
        methods {
            ctor fn New(operation: __il::Gc<crate::System::Net::WebOperation>, innerStream: __il::Gc<crate::System::IO::Stream>, contentLength: i64);
            virtual(42) fn ProcessReadAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            inst fn _ctor(operation: __il::Gc<crate::System::Net::WebOperation>, innerStream: __il::Gc<crate::System::IO::Stream>, contentLength: i64) = ".ctor";
            inst fn get_ContentLength() -> i64;
        }
    }
}
