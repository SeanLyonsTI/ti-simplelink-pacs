#[doc = "Register `DCOOVR1` reader"]
pub type R = crate::R<Dcoovr1Spec>;
#[doc = "Register `DCOOVR1` writer"]
pub type W = crate::W<Dcoovr1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sdmicode {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Sdmicode> for u8 {
    #[inline(always)]
    fn from(variant: Sdmicode) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sdmicode {
    type Ux = u8;
}
impl crate::IsEnum for Sdmicode {}
#[doc = "Field `SDMICODE` reader - Internal. Only to be used through TI provided API."]
pub type SdmicodeR = crate::FieldReader<Sdmicode>;
impl SdmicodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sdmicode> {
        match self.bits {
            255 => Some(Sdmicode::Allones),
            0 => Some(Sdmicode::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Sdmicode::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Sdmicode::Allzeros
    }
}
#[doc = "Field `SDMICODE` writer - Internal. Only to be used through TI provided API."]
pub type SdmicodeW<'a, REG> = crate::FieldWriter<'a, REG, 8, Sdmicode>;
impl<'a, REG> SdmicodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Sdmicode::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Sdmicode::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Finecode {
    #[doc = "127: Internal. Only to be used through TI provided API."]
    Allones = 127,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Finecode> for u8 {
    #[inline(always)]
    fn from(variant: Finecode) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Finecode {
    type Ux = u8;
}
impl crate::IsEnum for Finecode {}
#[doc = "Field `FINECODE` reader - Internal. Only to be used through TI provided API."]
pub type FinecodeR = crate::FieldReader<Finecode>;
impl FinecodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Finecode> {
        match self.bits {
            127 => Some(Finecode::Allones),
            0 => Some(Finecode::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Finecode::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Finecode::Allzeros
    }
}
#[doc = "Field `FINECODE` writer - Internal. Only to be used through TI provided API."]
pub type FinecodeW<'a, REG> = crate::FieldWriter<'a, REG, 7, Finecode>;
impl<'a, REG> FinecodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Finecode::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Finecode::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sdmicode(&self) -> SdmicodeR {
        SdmicodeR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn finecode(&self) -> FinecodeR {
        FinecodeR::new(((self.bits >> 8) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sdmicode(&mut self) -> SdmicodeW<Dcoovr1Spec> {
        SdmicodeW::new(self, 0)
    }
    #[doc = "Bits 8:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn finecode(&mut self) -> FinecodeW<Dcoovr1Spec> {
        FinecodeW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcoovr1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dcoovr1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dcoovr1Spec;
impl crate::RegisterSpec for Dcoovr1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dcoovr1::R`](R) reader structure"]
impl crate::Readable for Dcoovr1Spec {}
#[doc = "`write(|w| ..)` method takes [`dcoovr1::W`](W) writer structure"]
impl crate::Writable for Dcoovr1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DCOOVR1 to value 0"]
impl crate::Resettable for Dcoovr1Spec {
    const RESET_VALUE: u32 = 0;
}
