#[doc = "Register `DBGAUTH` writer"]
pub type W = crate::W<DbgauthSpec>;
#[doc = "Sets Authentication Status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Set {
    #[doc = "3: Secure Debug Authorized"]
    Sec = 3,
    #[doc = "2: Non-Secure Debug Authorized"]
    Nonsec = 2,
    #[doc = "1: Only Non-Invasive Debug Authorized"]
    Noninv = 1,
    #[doc = "0: Debug Unauthorized"]
    Unauth = 0,
}
impl From<Set> for u8 {
    #[inline(always)]
    fn from(variant: Set) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Set {
    type Ux = u8;
}
impl crate::IsEnum for Set {}
#[doc = "Field `SET` writer - Sets Authentication Status"]
pub type SetW<'a, REG> = crate::FieldWriter<'a, REG, 2, Set, crate::Safe>;
impl<'a, REG> SetW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Secure Debug Authorized"]
    #[inline(always)]
    pub fn sec(self) -> &'a mut crate::W<REG> {
        self.variant(Set::Sec)
    }
    #[doc = "Non-Secure Debug Authorized"]
    #[inline(always)]
    pub fn nonsec(self) -> &'a mut crate::W<REG> {
        self.variant(Set::Nonsec)
    }
    #[doc = "Only Non-Invasive Debug Authorized"]
    #[inline(always)]
    pub fn noninv(self) -> &'a mut crate::W<REG> {
        self.variant(Set::Noninv)
    }
    #[doc = "Debug Unauthorized"]
    #[inline(always)]
    pub fn unauth(self) -> &'a mut crate::W<REG> {
        self.variant(Set::Unauth)
    }
}
#[doc = "Field `CLR` writer - Clears Authentication Status"]
pub type ClrW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl W {
    #[doc = "Bits 0:1 - Sets Authentication Status"]
    #[inline(always)]
    #[must_use]
    pub fn set_(&mut self) -> SetW<DbgauthSpec> {
        SetW::new(self, 0)
    }
    #[doc = "Bits 16:17 - Clears Authentication Status"]
    #[inline(always)]
    #[must_use]
    pub fn clr(&mut self) -> ClrW<DbgauthSpec> {
        ClrW::new(self, 16)
    }
}
#[doc = "Debug Authentication. This register is used by ROM to store Debug Authnetication Status\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dbgauth::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DbgauthSpec;
impl crate::RegisterSpec for DbgauthSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`dbgauth::W`](W) writer structure"]
impl crate::Writable for DbgauthSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DBGAUTH to value 0"]
impl crate::Resettable for DbgauthSpec {
    const RESET_VALUE: u32 = 0;
}
