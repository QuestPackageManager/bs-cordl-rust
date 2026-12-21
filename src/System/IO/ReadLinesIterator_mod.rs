use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+ReadLinesIterator")]
cordl_type! {
    #[il2cpp("System.IO", "ReadLinesIterator", feature = "System+IO+ReadLinesIterator")]
    class ReadLinesIterator: crate::System::IO::Iterator_1<__il::Gc<__il::Il2CppString>> {
        fields {
            pub _path: __il::Gc<__il::Il2CppString>,
            pub _encoding: __il::Gc<crate::System::Text::Encoding>,
            pub _reader: __il::Gc<crate::System::IO::StreamReader>,
        }
        methods {
            virtual(11) fn Clone() -> __il::Gc<crate::System::IO::Iterator_1<__il::Gc<__il::Il2CppString>>>;
            static fn CreateIterator_Il2CppString_Encoding0(path: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>) -> __il::Gc<crate::System::IO::ReadLinesIterator> = "CreateIterator";
            static fn CreateIterator_StreamReader1(path: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>, reader: __il::Gc<crate::System::IO::StreamReader>) -> __il::Gc<crate::System::IO::ReadLinesIterator> = "CreateIterator";
            virtual(12) fn Dispose(disposing: bool);
            virtual(13) fn MoveNext() -> bool;
            ctor fn New(path: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>, reader: __il::Gc<crate::System::IO::StreamReader>);
            inst fn _ctor(path: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>, reader: __il::Gc<crate::System::IO::StreamReader>) = ".ctor";
        }
    }
}
