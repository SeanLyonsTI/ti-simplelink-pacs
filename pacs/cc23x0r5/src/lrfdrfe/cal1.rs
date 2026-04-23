#[doc = "Register `CAL1` reader"]
pub type R = crate::R<Cal1Spec>;
#[doc = "Register `CAL1` writer"]
pub type W = crate::W<Cal1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Fcbot {
    #[doc = "127: Internal. Only to be used through TI provided API."]
    Allones = 127,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Fcbot> for u8 {
    #[inline(always)]
    fn from(variant: Fcbot) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Fcbot {
    type Ux = u8;
}
impl crate::IsEnum for Fcbot {}
#[doc = "Field `FCBOT` reader - Internal. Only to be used through TI provided API."]
pub type FcbotR = crate::FieldReader<Fcbot>;
impl FcbotR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Fcbot> {
        match self.bits {
            127 => Some(Fcbot::Allones),
            0 => Some(Fcbot::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Fcbot::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Fcbot::Allzeros
    }
}
#[doc = "Field `FCBOT` writer - Internal. Only to be used through TI provided API."]
pub type FcbotW<'a, REG> = crate::FieldWriter<'a, REG, 7, Fcbot>;
impl<'a, REG> FcbotW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Fcbot::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Fcbot::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spare7 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Spare7> for bool {
    #[inline(always)]
    fn from(variant: Spare7) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SPARE7` reader - Internal. Only to be used through TI provided API."]
pub type Spare7R = crate::BitReader<Spare7>;
impl Spare7R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Spare7 {
        match self.bits {
            true => Spare7::One,
            false => Spare7::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Spare7::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Spare7::Zero
    }
}
#[doc = "Field `SPARE7` writer - Internal. Only to be used through TI provided API."]
pub type Spare7W<'a, REG> = crate::BitWriter<'a, REG, Spare7>;
impl<'a, REG> Spare7W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Spare7::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Spare7::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Fctop {
    #[doc = "127: Internal. Only to be used through TI provided API."]
    Allones = 127,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Fctop> for u8 {
    #[inline(always)]
    fn from(variant: Fctop) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Fctop {
    type Ux = u8;
}
impl crate::IsEnum for Fctop {}
#[doc = "Field `FCTOP` reader - Internal. Only to be used through TI provided API."]
pub type FctopR = crate::FieldReader<Fctop>;
impl FctopR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Fctop> {
        match self.bits {
            127 => Some(Fctop::Allones),
            0 => Some(Fctop::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Fctop::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Fctop::Allzeros
    }
}
#[doc = "Field `FCTOP` writer - Internal. Only to be used through TI provided API."]
pub type FctopW<'a, REG> = crate::FieldWriter<'a, REG, 7, Fctop>;
impl<'a, REG> FctopW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Fctop::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Fctop::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spare15 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Spare15> for bool {
    #[inline(always)]
    fn from(variant: Spare15) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SPARE15` reader - Internal. Only to be used through TI provided API."]
pub type Spare15R = crate::BitReader<Spare15>;
impl Spare15R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Spare15 {
        match self.bits {
            true => Spare15::One,
            false => Spare15::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Spare15::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Spare15::Zero
    }
}
#[doc = "Field `SPARE15` writer - Internal. Only to be used through TI provided API."]
pub type Spare15W<'a, REG> = crate::BitWriter<'a, REG, Spare15>;
impl<'a, REG> Spare15W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Spare15::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Spare15::Zero)
    }
}
impl R {
    #[doc = "Bits 0:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fcbot(&self) -> FcbotR {
        FcbotR::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare7(&self) -> Spare7R {
        Spare7R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fctop(&self) -> FctopR {
        FctopR::new(((self.bits >> 8) & 0x7f) as u8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare15(&self) -> Spare15R {
        Spare15R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fcbot(&mut self) -> FcbotW<Cal1Spec> {
        FcbotW::new(self, 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare7(&mut self) -> Spare7W<Cal1Spec> {
        Spare7W::new(self, 7)
    }
    #[doc = "Bits 8:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fctop(&mut self) -> FctopW<Cal1Spec> {
        FctopW::new(self, 8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare15(&mut self) -> Spare15W<Cal1Spec> {
        Spare15W::new(self, 15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cal1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cal1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cal1Spec;
impl crate::RegisterSpec for Cal1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cal1::R`](R) reader structure"]
impl crate::Readable for Cal1Spec {}
#[doc = "`write(|w| ..)` method takes [`cal1::W`](W) writer structure"]
impl crate::Writable for Cal1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CAL1 to value 0"]
impl crate::Resettable for Cal1Spec {
    const RESET_VALUE: u32 = 0;
}
