#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XDocumentWrapper")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct XDocumentWrapper {
    __cordl_parent: crate::Newtonsoft::Json::Converters::XContainerWrapper,
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XDocumentWrapper")]
unsafe impl quest_hook::libil2cpp::Type for crate::Newtonsoft::Json::Converters::XDocumentWrapper {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "Newtonsoft.Json.Converters";
    const CLASS_NAME: &'static str = "XDocumentWrapper";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "Newtonsoft.Json.Converters",
                "XDocumentWrapper",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "Newtonsoft.Json.Converters", "XDocumentWrapper"
                )
            })
        })
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.class()
            .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_argument(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_value_parameter(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
}
#[cfg(feature = "Newtonsoft+Json+Converters+XDocumentWrapper")]
impl std::ops::Deref for crate::Newtonsoft::Json::Converters::XDocumentWrapper {
    type Target = crate::Newtonsoft::Json::Converters::XContainerWrapper;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "Newtonsoft+Json+Converters+XDocumentWrapper")]
impl std::ops::DerefMut for crate::Newtonsoft::Json::Converters::XDocumentWrapper {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "Newtonsoft+Json+Converters+XDocumentWrapper")]
impl crate::Newtonsoft::Json::Converters::XDocumentWrapper {
    pub fn AppendChild(
        &mut self,
        newChild: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>,
    > {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 21u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    21u16, "AppendChild"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode> =
            unsafe { cordl_method_info.invoke_unchecked(self, (newChild))? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateAttribute_Il2CppString1(
        &mut self,
        qualifiedName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        namespaceUri: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        value: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::Newtonsoft::Json::Converters::IXmlNode,
                            >,
                            3usize,
                        >("CreateAttribute")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateAttribute", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode> = unsafe {
            cordl_method_info.invoke_unchecked(self, (qualifiedName, namespaceUri, value))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn CreateAttribute_Il2CppString_Il2CppString0(
        &mut self,
        name: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        value: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::Newtonsoft::Json::Converters::IXmlNode,
                            >,
                            2usize,
                        >("CreateAttribute")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateAttribute", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode> =
            unsafe { cordl_method_info.invoke_unchecked(self, (name, value))? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateCDataSection(
        &mut self,
        data: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppString,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::Newtonsoft::Json::Converters::IXmlNode,
                            >,
                            1usize,
                        >("CreateCDataSection")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateCDataSection", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode> =
            unsafe { cordl_method_info.invoke_unchecked(self, (data))? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateComment(
        &mut self,
        text: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppString,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::Newtonsoft::Json::Converters::IXmlNode,
                            >,
                            1usize,
                        >("CreateComment")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateComment", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode> =
            unsafe { cordl_method_info.invoke_unchecked(self, (text))? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateElement_Il2CppString0(
        &mut self,
        elementName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlElement>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppString,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::Newtonsoft::Json::Converters::IXmlElement,
                            >,
                            1usize,
                        >("CreateElement")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateElement", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::Newtonsoft::Json::Converters::IXmlElement,
        > = unsafe { cordl_method_info.invoke_unchecked(self, (elementName))? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateElement_Il2CppString1(
        &mut self,
        qualifiedName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        namespaceUri: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlElement>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_method::<(
                                quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                                quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            ), (), quest_hook::libil2cpp::Gc<
                                crate::Newtonsoft::Json::Converters::IXmlElement,
                            >, 2usize>("CreateElement")
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "CreateElement",
                                    2usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::Newtonsoft::Json::Converters::IXmlElement,
        > = unsafe { cordl_method_info.invoke_unchecked(self, (qualifiedName, namespaceUri))? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateProcessingInstruction(
        &mut self,
        target: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        data: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::Newtonsoft::Json::Converters::IXmlNode,
                            >,
                            2usize,
                        >("CreateProcessingInstruction")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateProcessingInstruction", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode> =
            unsafe { cordl_method_info.invoke_unchecked(self, (target, data))? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateSignificantWhitespace(
        &mut self,
        text: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppString,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::Newtonsoft::Json::Converters::IXmlNode,
                            >,
                            1usize,
                        >("CreateSignificantWhitespace")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateSignificantWhitespace", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode> =
            unsafe { cordl_method_info.invoke_unchecked(self, (text))? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateTextNode(
        &mut self,
        text: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppString,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::Newtonsoft::Json::Converters::IXmlNode,
                            >,
                            1usize,
                        >("CreateTextNode")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateTextNode", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode> =
            unsafe { cordl_method_info.invoke_unchecked(self, (text))? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateWhitespace(
        &mut self,
        text: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppString,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::Newtonsoft::Json::Converters::IXmlNode,
                            >,
                            1usize,
                        >("CreateWhitespace")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateWhitespace", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode> =
            unsafe { cordl_method_info.invoke_unchecked(self, (text))? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateXmlDeclaration(
        &mut self,
        version: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        encoding: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        standalone: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::Newtonsoft::Json::Converters::IXmlNode,
                            >,
                            3usize,
                        >("CreateXmlDeclaration")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateXmlDeclaration", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode> =
            unsafe { cordl_method_info.invoke_unchecked(self, (version, encoding, standalone))? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateXmlDocumentType(
        &mut self,
        name: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        publicId: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        systemId: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        internalSubset: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::Newtonsoft::Json::Converters::IXmlNode,
                            >,
                            4usize,
                        >("CreateXmlDocumentType")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateXmlDocumentType", 4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode> = unsafe {
            cordl_method_info.invoke_unchecked(self, (name, publicId, systemId, internalSubset))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        document: quest_hook::libil2cpp::Gc<crate::System::Xml::Linq::XDocument>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::System::Xml::Linq::XDocument,
                            >),
                            (),
                            (),
                            1usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching constructor found for {}(...) Cause: {e:?}", <
                                Self as quest_hook::libil2cpp::Type > ::class()
                            )
                        })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (document))? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        document: quest_hook::libil2cpp::Gc<crate::System::Xml::Linq::XDocument>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::System::Xml::Linq::XDocument,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (document))? };
        Ok(__cordl_ret.into())
    }
    pub fn get_ChildNodes(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>,
            >,
        >,
    > {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 16u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    16u16, "get_ChildNodes"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>,
            >,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_Document(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::System::Xml::Linq::XDocument>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::System::Xml::Linq::XDocument,
                            >,
                            0usize,
                        >("get_Document")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_Document", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::System::Xml::Linq::XDocument> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_DocumentElement(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::Converters::IXmlElement>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_method::<(), (), quest_hook::libil2cpp::Gc<
                                crate::Newtonsoft::Json::Converters::IXmlElement,
                            >, 0usize>("get_DocumentElement")
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "get_DocumentElement",
                                    0usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::Newtonsoft::Json::Converters::IXmlElement,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_HasChildNodes(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 23u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    23u16, "get_HasChildNodes"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XDocumentWrapper")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::Newtonsoft::Json::Converters::XDocumentWrapper
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XDocumentWrapper")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::Newtonsoft::Json::Converters::XDocumentWrapper
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "Newtonsoft+Json+Converters+XDocumentWrapper")]
impl AsRef<crate::Newtonsoft::Json::Converters::IXmlDocument>
    for crate::Newtonsoft::Json::Converters::XDocumentWrapper
{
    fn as_ref(&self) -> &crate::Newtonsoft::Json::Converters::IXmlDocument {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Newtonsoft+Json+Converters+XDocumentWrapper")]
impl AsMut<crate::Newtonsoft::Json::Converters::IXmlDocument>
    for crate::Newtonsoft::Json::Converters::XDocumentWrapper
{
    fn as_mut(&mut self) -> &mut crate::Newtonsoft::Json::Converters::IXmlDocument {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Newtonsoft+Json+Converters+XDocumentWrapper")]
impl AsRef<crate::Newtonsoft::Json::Converters::IXmlNode>
    for crate::Newtonsoft::Json::Converters::XDocumentWrapper
{
    fn as_ref(&self) -> &crate::Newtonsoft::Json::Converters::IXmlNode {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Newtonsoft+Json+Converters+XDocumentWrapper")]
impl AsMut<crate::Newtonsoft::Json::Converters::IXmlNode>
    for crate::Newtonsoft::Json::Converters::XDocumentWrapper
{
    fn as_mut(&mut self) -> &mut crate::Newtonsoft::Json::Converters::IXmlNode {
        unsafe { std::mem::transmute(self) }
    }
}
