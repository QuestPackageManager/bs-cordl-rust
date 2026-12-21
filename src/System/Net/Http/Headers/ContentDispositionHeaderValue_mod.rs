use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+ContentDispositionHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "ContentDispositionHeaderValue", feature = "System+Net+Http+Headers+ContentDispositionHeaderValue")]
    class ContentDispositionHeaderValue: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub dispositionType: __il::Gc<__il::Il2CppString>,
            pub parameters: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::Headers::NameValueHeaderValue>>>,
        }
        methods {
            static fn EncodeBase64Value(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn EncodeRFC5987(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_0();
            ctor fn New_ContentDispositionHeaderValue2(source: __il::Gc<crate::System::Net::Http::Headers::ContentDispositionHeaderValue>);
            ctor fn New_Il2CppString1(dispositionType: __il::Gc<__il::Il2CppString>);
            inst fn SetValue(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::ContentDispositionHeaderValue>>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ContentDispositionHeaderValue2(source: __il::Gc<crate::System::Net::Http::Headers::ContentDispositionHeaderValue>) = ".ctor";
            inst fn _ctor_Il2CppString1(dispositionType: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Parameters() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::System::Net::Http::Headers::NameValueHeaderValue>>>;
            inst fn set_DispositionType(value: __il::Gc<__il::Il2CppString>);
            inst fn set_FileName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_FileNameStar(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
