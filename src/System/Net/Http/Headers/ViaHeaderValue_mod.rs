use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+ViaHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "ViaHeaderValue", feature = "System+Net+Http+Headers+ViaHeaderValue")]
    class ViaHeaderValue: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub _Comment_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _ProtocolName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _ProtocolVersion_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _ReceivedBy_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, minimalCount: i32, result: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::Headers::ViaHeaderValue>>>>) -> bool;
            static fn TryParseElement(lexer: __il::Gc<crate::System::Net::Http::Headers::Lexer>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::ViaHeaderValue>>, t: __il::ByRefMut<crate::System::Net::Http::Headers::Token>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_Comment() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ProtocolName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ProtocolVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ReceivedBy() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Comment(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ProtocolName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ProtocolVersion(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ReceivedBy(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
