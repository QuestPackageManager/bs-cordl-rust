use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+MonoChunkStream")]
cordl_type! {
    #[il2cpp("System.Net", "MonoChunkStream", feature = "System+Net+MonoChunkStream")]
    class MonoChunkStream: crate::System::Net::WebReadStream {
        fields {
            pub _Headers_k__BackingField: __il::Gc<crate::System::Net::WebHeaderCollection>,
            pub _Decoder_k__BackingField: __il::Gc<crate::System::Net::MonoChunkParser>,
        }
        methods {
            virtual(43) fn FinishReading(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New(operation: __il::Gc<crate::System::Net::WebOperation>, innerStream: __il::Gc<crate::System::IO::Stream>, headers: __il::Gc<crate::System::Net::WebHeaderCollection>);
            virtual(42) fn ProcessReadAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            static fn ThrowExpectingChunkTrailer();
            inst fn __n__0(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "<>n__0";
            inst fn _ctor(operation: __il::Gc<crate::System::Net::WebOperation>, innerStream: __il::Gc<crate::System::IO::Stream>, headers: __il::Gc<crate::System::Net::WebHeaderCollection>) = ".ctor";
            inst fn get_Decoder() -> __il::Gc<crate::System::Net::MonoChunkParser>;
        }
    }
}
