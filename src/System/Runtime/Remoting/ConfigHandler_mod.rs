use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+ConfigHandler")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "ConfigHandler", feature = "System+Runtime+Remoting+ConfigHandler")]
    class ConfigHandler: __il::Il2CppObject {
        implements {
            crate::Mono::Xml::SmallXmlParser_IContentHandler,
        }
        fields {
            pub typeEntries: __il::Gc<crate::System::Collections::ArrayList>,
            pub channelInstances: __il::Gc<crate::System::Collections::ArrayList>,
            pub currentChannel: __il::Gc<crate::System::Runtime::Remoting::ChannelData>,
            pub currentProviderData: __il::Gc<crate::System::Collections::Stack>,
            pub currentClientUrl: __il::Gc<__il::Il2CppString>,
            pub appName: __il::Gc<__il::Il2CppString>,
            pub currentXmlPath: __il::Gc<__il::Il2CppString>,
            pub onlyDelayedChannels: bool,
        }
        methods {
            inst fn CheckPath(path: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn ExtractAssembly(_cordl_type: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetNotNull(attrs: __il::Gc<crate::Mono::Xml::SmallXmlParser_IAttrList>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(onlyDelayedChannels: bool);
            inst fn OnChars(ch: __il::Gc<__il::Il2CppString>);
            inst fn OnEndElement(name: __il::Gc<__il::Il2CppString>);
            inst fn OnEndParsing(parser: __il::Gc<crate::Mono::Xml::SmallXmlParser>);
            inst fn OnIgnorableWhitespace(s: __il::Gc<__il::Il2CppString>);
            inst fn OnProcessingInstruction(name: __il::Gc<__il::Il2CppString>, text: __il::Gc<__il::Il2CppString>);
            inst fn OnStartElement(name: __il::Gc<__il::Il2CppString>, attrs: __il::Gc<crate::Mono::Xml::SmallXmlParser_IAttrList>);
            inst fn OnStartParsing(parser: __il::Gc<crate::Mono::Xml::SmallXmlParser>);
            inst fn ParseElement(name: __il::Gc<__il::Il2CppString>, attrs: __il::Gc<crate::Mono::Xml::SmallXmlParser_IAttrList>);
            inst fn ParseTime(s: __il::Gc<__il::Il2CppString>) -> crate::System::TimeSpan;
            inst fn ReadChannel(attrs: __il::Gc<crate::Mono::Xml::SmallXmlParser_IAttrList>, isTemplate: bool);
            inst fn ReadClientActivated(attrs: __il::Gc<crate::Mono::Xml::SmallXmlParser_IAttrList>);
            inst fn ReadClientWellKnown(attrs: __il::Gc<crate::Mono::Xml::SmallXmlParser_IAttrList>);
            inst fn ReadCustomProviderData(name: __il::Gc<__il::Il2CppString>, attrs: __il::Gc<crate::Mono::Xml::SmallXmlParser_IAttrList>);
            inst fn ReadInteropXml(attrs: __il::Gc<crate::Mono::Xml::SmallXmlParser_IAttrList>, isElement: bool);
            inst fn ReadLifetine(attrs: __il::Gc<crate::Mono::Xml::SmallXmlParser_IAttrList>);
            inst fn ReadPreload(attrs: __il::Gc<crate::Mono::Xml::SmallXmlParser_IAttrList>);
            inst fn ReadProvider(name: __il::Gc<__il::Il2CppString>, attrs: __il::Gc<crate::Mono::Xml::SmallXmlParser_IAttrList>, isTemplate: bool) -> __il::Gc<crate::System::Runtime::Remoting::ProviderData>;
            inst fn ReadServiceActivated(attrs: __il::Gc<crate::Mono::Xml::SmallXmlParser_IAttrList>);
            inst fn ReadServiceWellKnown(attrs: __il::Gc<crate::Mono::Xml::SmallXmlParser_IAttrList>);
            inst fn ValidatePath(element: __il::Gc<__il::Il2CppString>, paths: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(onlyDelayedChannels: bool) = ".ctor";
        }
    }
}
