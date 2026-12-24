use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Util+Tokenizer")]
cordl_type! {
    #[il2cpp("System.Security.Util", "Tokenizer", feature = "System+Security+Util+Tokenizer")]
    class Tokenizer: __il::Il2CppObject {
        fields {
            pub LineNo: i32,
            pub _inProcessingTag: i32,
            pub _inBytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub _inChars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub _inString: __il::Gc<__il::Il2CppString>,
            pub _inIndex: i32,
            pub _inSize: i32,
            pub _inSavedCharacter: i32,
            pub _inTokenSource: crate::System::Security::Util::Tokenizer_TokenSource,
            pub _inTokenReader: __il::Gc<crate::System::Security::Util::Tokenizer_ITokenReader>,
            pub _maker: __il::Gc<crate::System::Security::Util::Tokenizer_StringMaker>,
            pub _searchStrings: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _replaceStrings: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _inNestedIndex: i32,
            pub _inNestedSize: i32,
            pub _inNestedString: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "System+Security+Util+Tokenizer+ITokenReader")]
            ITokenReader = crate::System::Security::Util::Tokenizer_ITokenReader;
            #[cfg(feature = "System+Security+Util+Tokenizer+StreamTokenReader")]
            pub StreamTokenReader = crate::System::Security::Util::Tokenizer_StreamTokenReader;
            #[cfg(feature = "System+Security+Util+Tokenizer+StringMaker")]
            pub StringMaker = crate::System::Security::Util::Tokenizer_StringMaker;
            #[cfg(feature = "System+Security+Util+Tokenizer+TokenSource")]
            pub TokenSource = crate::System::Security::Util::Tokenizer_TokenSource;
        }
        methods {
            inst fn BasicInitialization();
            inst fn ChangeFormat(encoding: __il::Gc<crate::System::Text::Encoding>);
            inst fn GetStringToken() -> __il::Gc<__il::Il2CppString>;
            inst fn GetTokens(stream: __il::Gc<crate::System::Security::Util::TokenizerStream>, maxNum: i32, endAfterKet: bool);
            ctor fn New(input: __il::Gc<__il::Il2CppString>);
            inst fn Recycle();
            inst fn _ctor(input: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Security+Util+Tokenizer+ITokenReader")]
cordl_type! {
    #[il2cpp("System.Security.Util", "Tokenizer/ITokenReader", feature = "System+Security+Util+Tokenizer+ITokenReader")]
    interface Tokenizer_ITokenReader, contract = Tokenizer_ITokenReader_Methods {
        methods {
            virtual(0) fn Read() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Security+Util+Tokenizer+StreamTokenReader")]
cordl_type! {
    #[il2cpp("System.Security.Util", "Tokenizer/StreamTokenReader", feature = "System+Security+Util+Tokenizer+StreamTokenReader")]
    class Tokenizer_StreamTokenReader: __il::Il2CppObject {
        implements {
            crate::System::Security::Util::Tokenizer_ITokenReader,
        }
        fields {
            pub _in: __il::Gc<crate::System::IO::StreamReader>,
            pub _numCharRead: i32,
        }
        methods {
            ctor fn New(input: __il::Gc<crate::System::IO::StreamReader>);
            virtual(5) fn Read() -> i32;
            inst fn _ctor(input: __il::Gc<crate::System::IO::StreamReader>) = ".ctor";
            inst fn get_NumCharEncountered() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Security+Util+Tokenizer+StringMaker")]
cordl_type! {
    #[il2cpp("System.Security.Util", "Tokenizer/StringMaker", feature = "System+Security+Util+Tokenizer+StringMaker")]
    class Tokenizer_StringMaker: __il::Il2CppObject {
        fields {
            pub aStrings: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub cStringsMax: u32,
            pub cStringsUsed: u32,
            pub _outStringBuilder: __il::Gc<crate::System::Text::StringBuilder>,
            pub _outChars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub _outIndex: i32,
        }
        methods {
            inst fn CompareStringAndChars(str: __il::Gc<__il::Il2CppString>, a: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, l: i32) -> bool;
            static fn HashCharArray(a: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, l: i32) -> u32;
            static fn HashString(str: __il::Gc<__il::Il2CppString>) -> u32;
            inst fn MakeString() -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Security+Util+Tokenizer+TokenSource")]
cordl_type! {
    #[il2cpp("System.Security.Util", "Tokenizer/TokenSource")]
    enum Tokenizer_TokenSource: i32 {
        ASCIIByteArray = 2i32,
        CharArray = 3i32,
        NestedStrings = 5i32,
        Other = 6i32,
        String = 4i32,
        UTF8ByteArray = 1i32,
        UnicodeByteArray = 0i32,
    }
}
