#[doc = "Register `PHAOUT0_LFSR0INM` writer"]
pub type W = crate::W<Phaout0Lfsr0inmSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Lfsr0inmVal {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Lfsr0inmVal> for u16 {
    #[inline(always)]
    fn from(variant: Lfsr0inmVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Lfsr0inmVal {
    type Ux = u16;
}
impl crate::IsEnum for Lfsr0inmVal {}
#[doc = "Field `LFSR0INM_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Lfsr0inmValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Lfsr0inmVal>;
impl<'a, REG> Lfsr0inmValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Lfsr0inmVal::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Lfsr0inmVal::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Phaout0Val {
    #[doc = "56535: Internal. Only to be used through TI provided API."]
    Allones = 56535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Phaout0Val> for u16 {
    #[inline(always)]
    fn from(variant: Phaout0Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Phaout0Val {
    type Ux = u16;
}
impl crate::IsEnum for Phaout0Val {}
#[doc = "Field `PHAOUT0_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Phaout0ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Phaout0Val>;
impl<'a, REG> Phaout0ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Phaout0Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Phaout0Val::Allzeros)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lfsr0inm_val(&mut self) -> Lfsr0inmValW<Phaout0Lfsr0inmSpec> {
        Lfsr0inmValW::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn phaout0_val(&mut self) -> Phaout0ValW<Phaout0Lfsr0inmSpec> {
        Phaout0ValW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`phaout0_lfsr0inm::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Phaout0Lfsr0inmSpec;
impl crate::RegisterSpec for Phaout0Lfsr0inmSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`phaout0_lfsr0inm::W`](W) writer structure"]
impl crate::Writable for Phaout0Lfsr0inmSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PHAOUT0_LFSR0INM to value 0"]
impl crate::Resettable for Phaout0Lfsr0inmSpec {
    const RESET_VALUE: u32 = 0;
}
