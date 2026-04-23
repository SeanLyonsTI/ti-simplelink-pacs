#[doc = "Register `AONRCLR1` writer"]
pub type W = crate::W<Aonrclr1Spec>;
#[doc = "Write 1 to clear AONRSTA1.FLAG\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Flag {
    #[doc = "262143: Clear all flags"]
    AllClr = 262143,
    #[doc = "0: No flags changed status"]
    Noeff = 0,
}
impl From<Flag> for u32 {
    #[inline(always)]
    fn from(variant: Flag) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Flag {
    type Ux = u32;
}
impl crate::IsEnum for Flag {}
#[doc = "Field `FLAG` writer - Write 1 to clear AONRSTA1.FLAG"]
pub type FlagW<'a, REG> = crate::FieldWriter<'a, REG, 18, Flag>;
impl<'a, REG> FlagW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u32>,
{
    #[doc = "Clear all flags"]
    #[inline(always)]
    pub fn all_clr(self) -> &'a mut crate::W<REG> {
        self.variant(Flag::AllClr)
    }
    #[doc = "No flags changed status"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Flag::Noeff)
    }
}
#[doc = "Write 1 to clear AONRSTA1.VDDIOPGIO.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vddiopgio {
    #[doc = "1: Clear flag"]
    Clr = 1,
    #[doc = "0: No effect"]
    Noeff = 0,
}
impl From<Vddiopgio> for bool {
    #[inline(always)]
    fn from(variant: Vddiopgio) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `VDDIOPGIO` writer - Write 1 to clear AONRSTA1.VDDIOPGIO."]
pub type VddiopgioW<'a, REG> = crate::BitWriter<'a, REG, Vddiopgio>;
impl<'a, REG> VddiopgioW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear flag"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Vddiopgio::Clr)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Vddiopgio::Noeff)
    }
}
impl W {
    #[doc = "Bits 0:17 - Write 1 to clear AONRSTA1.FLAG"]
    #[inline(always)]
    #[must_use]
    pub fn flag(&mut self) -> FlagW<Aonrclr1Spec> {
        FlagW::new(self, 0)
    }
    #[doc = "Bit 20 - Write 1 to clear AONRSTA1.VDDIOPGIO."]
    #[inline(always)]
    #[must_use]
    pub fn vddiopgio(&mut self) -> VddiopgioW<Aonrclr1Spec> {
        VddiopgioW::new(self, 20)
    }
}
#[doc = "AON register clear 1 Clear the AON flags that can be read through AONRSTA1.FLAG\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`aonrclr1::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Aonrclr1Spec;
impl crate::RegisterSpec for Aonrclr1Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`aonrclr1::W`](W) writer structure"]
impl crate::Writable for Aonrclr1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets AONRCLR1 to value 0"]
impl crate::Resettable for Aonrclr1Spec {
    const RESET_VALUE: u32 = 0;
}
