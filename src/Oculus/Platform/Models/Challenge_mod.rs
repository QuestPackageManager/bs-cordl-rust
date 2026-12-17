#[cfg(feature = "cordl_class_Oculus+Platform+Models+Challenge")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct Challenge {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub CreationType: crate::Oculus::Platform::ChallengeCreationType,
    pub Description: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub EndDate: crate::System::DateTime,
    pub _cordl_ID: u64,
    pub InvitedUsersOptional: quest_hook::libil2cpp::Gc<crate::Oculus::Platform::Models::UserList>,
    pub InvitedUsers: quest_hook::libil2cpp::Gc<crate::Oculus::Platform::Models::UserList>,
    pub Leaderboard: quest_hook::libil2cpp::Gc<crate::Oculus::Platform::Models::Leaderboard>,
    pub ParticipantsOptional: quest_hook::libil2cpp::Gc<crate::Oculus::Platform::Models::UserList>,
    pub Participants: quest_hook::libil2cpp::Gc<crate::Oculus::Platform::Models::UserList>,
    pub StartDate: crate::System::DateTime,
    pub Title: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub Visibility: crate::Oculus::Platform::ChallengeVisibility,
}
#[cfg(feature = "cordl_class_Oculus+Platform+Models+Challenge")]
unsafe impl quest_hook::libil2cpp::Type for crate::Oculus::Platform::Models::Challenge {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "Oculus.Platform.Models";
    const CLASS_NAME: &'static str = "Challenge";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("Oculus.Platform.Models", "Challenge")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "Oculus.Platform.Models", "Challenge"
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
#[cfg(feature = "Oculus+Platform+Models+Challenge")]
impl std::ops::Deref for crate::Oculus::Platform::Models::Challenge {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "Oculus+Platform+Models+Challenge")]
impl std::ops::DerefMut for crate::Oculus::Platform::Models::Challenge {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "Oculus+Platform+Models+Challenge")]
impl crate::Oculus::Platform::Models::Challenge {
    pub fn New(
        o: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(crate::System::IntPtr), (), (), 1usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (o))? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        o: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (crate::System::IntPtr),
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
            unsafe { cordl_method_info.invoke_unchecked(self, (o))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_Oculus+Platform+Models+Challenge")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::Oculus::Platform::Models::Challenge {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_Oculus+Platform+Models+Challenge")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::Oculus::Platform::Models::Challenge {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
