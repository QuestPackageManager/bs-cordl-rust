use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ContentDecodeStream")]
cordl_type! {
    #[il2cpp("System.Net", "ContentDecodeStream", feature = "System+Net+ContentDecodeStream")]
    class ContentDecodeStream: crate::System::Net::WebReadStream {
        fields {
            pub _OriginalInnerStream_k__BackingField: __il::Gc<crate::System::IO::Stream>,
        }
        types {
            #[cfg(feature = "System+Net+ContentDecodeStream+Mode")]
            pub Mode = crate::System::Net::ContentDecodeStream_Mode;
        }
        methods {
            static fn Create(operation: __il::Gc<crate::System::Net::WebOperation>, innerStream: __il::Gc<crate::System::IO::Stream>, mode: crate::System::Net::ContentDecodeStream_Mode) -> __il::Gc<crate::System::Net::ContentDecodeStream>;
            virtual(43) fn FinishReading(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New(operation: __il::Gc<crate::System::Net::WebOperation>, decodeStream: __il::Gc<crate::System::IO::Stream>, originalInnerStream: __il::Gc<crate::System::IO::Stream>);
            virtual(42) fn ProcessReadAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            inst fn _ctor(operation: __il::Gc<crate::System::Net::WebOperation>, decodeStream: __il::Gc<crate::System::IO::Stream>, originalInnerStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn get_OriginalInnerStream() -> __il::Gc<crate::System::IO::Stream>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+ContentDecodeStream+Mode")]
cordl_type! {
    #[il2cpp("System.Net", "ContentDecodeStream/Mode")]
    enum ContentDecodeStream_Mode: i32 {
        Deflate = 1i32,
        GZip = 0i32,
    }
}
