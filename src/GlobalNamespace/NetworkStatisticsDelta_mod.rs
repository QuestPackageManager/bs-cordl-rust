#[cfg(feature = "cordl_class_NetworkStatisticsDelta")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct NetworkStatisticsDelta {
    pub packetsSentDelta: i64,
    pub packetsReceivedDelta: i64,
    pub bytesSentDelta: i64,
    pub bytesReceivedDelta: i64,
    pub packetsLostDelta: i64,
    pub packetsSentEncryptedDelta: i64,
    pub packetsSentPlaintextDelta: i64,
    pub packetsSentRejectedDelta: i64,
    pub packetsReceivedEncryptedDelta: i64,
    pub packetsReceivedPlaintextDelta: i64,
    pub packetsReceivedRejectedDelta: i64,
    pub encryptionProcessingTimeDelta: i64,
    pub decryptionProcessingTimeDelta: i64,
}
#[cfg(feature = "cordl_class_NetworkStatisticsDelta")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::NetworkStatisticsDelta {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "NetworkStatisticsDelta";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "NetworkStatisticsDelta")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "NetworkStatisticsDelta"))
        })
    }
    fn matches_value_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref() && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
}
#[cfg(feature = "cordl_class_NetworkStatisticsDelta")]
unsafe impl quest_hook::libil2cpp::Argument for crate::GlobalNamespace::NetworkStatisticsDelta {
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_argument(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn invokable(&mut self) -> *mut ::std::ffi::c_void {
        self as *mut Self as *mut ::std::ffi::c_void
    }
}
#[cfg(feature = "cordl_class_NetworkStatisticsDelta")]
unsafe impl quest_hook::libil2cpp::Parameter for crate::GlobalNamespace::NetworkStatisticsDelta {
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_parameter(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Parameter>::Actual) -> Self {
        actual
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Parameter>::Actual {
        self
    }
}
#[cfg(feature = "cordl_class_NetworkStatisticsDelta")]
unsafe impl quest_hook::libil2cpp::Returned for crate::GlobalNamespace::NetworkStatisticsDelta {
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()))
        }
    }
}
#[cfg(feature = "cordl_class_NetworkStatisticsDelta")]
unsafe impl quest_hook::libil2cpp::Return for crate::GlobalNamespace::NetworkStatisticsDelta {
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_return(ty)
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Return>::Actual {
        self
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Return>::Actual) -> Self {
        actual
    }
}
#[cfg(feature = "cordl_class_NetworkStatisticsDelta")]
unsafe impl quest_hook::libil2cpp::ThisArgument for crate::GlobalNamespace::NetworkStatisticsDelta {
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "NetworkStatisticsDelta")]
impl crate::GlobalNamespace::NetworkStatisticsDelta {
    pub fn _ctor(
        &mut self,
        packetsSentDelta: i64,
        packetsReceivedDelta: i64,
        bytesSentDelta: i64,
        bytesReceivedDelta: i64,
        packetsLostDelta: i64,
        packetsSentEncryptedDelta: i64,
        packetsSentPlaintextDelta: i64,
        packetsSentRejectedDelta: i64,
        packetsReceivedEncryptedDelta: i64,
        packetsReceivedPlaintextDelta: i64,
        packetsReceivedRejectedDelta: i64,
        encryptionProcessingTimeDelta: i64,
        decryptionProcessingTimeDelta: i64,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            i64,
                            i64,
                            i64,
                            i64,
                            i64,
                            i64,
                            i64,
                            i64,
                            i64,
                            i64,
                            i64,
                            i64,
                            i64,
                        ), (), quest_hook::libil2cpp::Void, 13usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                13usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    packetsSentDelta,
                    packetsReceivedDelta,
                    bytesSentDelta,
                    bytesReceivedDelta,
                    packetsLostDelta,
                    packetsSentEncryptedDelta,
                    packetsSentPlaintextDelta,
                    packetsSentRejectedDelta,
                    packetsReceivedEncryptedDelta,
                    packetsReceivedPlaintextDelta,
                    packetsReceivedRejectedDelta,
                    encryptionProcessingTimeDelta,
                    decryptionProcessingTimeDelta,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
