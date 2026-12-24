use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlResolver")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlResolver", feature = "System+Xml+XmlResolver")]
    class XmlResolver: __il::Il2CppObject, contract = XmlResolver_Methods {
        methods {
            abstract(4) fn GetEntity(absoluteUri: __il::Gc<crate::System::Uri>, role: __il::Gc<__il::Il2CppString>, ofObjectToReturn: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(7) fn GetEntityAsync(absoluteUri: __il::Gc<crate::System::Uri>, role: __il::Gc<__il::Il2CppString>, ofObjectToReturn: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppObject>>>;
            ctor fn New();
            virtual(5) fn ResolveUri(baseUri: __il::Gc<crate::System::Uri>, relativeUri: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Uri>;
            virtual(6) fn SupportsType(absoluteUri: __il::Gc<crate::System::Uri>, _cordl_type: __il::Gc<crate::System::Type>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
