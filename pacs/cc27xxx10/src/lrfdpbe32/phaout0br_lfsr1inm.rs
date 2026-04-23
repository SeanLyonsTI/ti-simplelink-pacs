#[doc = "Register `PHAOUT0BR_LFSR1INM` reader"]
pub type R = crate::R<Phaout0brLfsr1inmSpec>;
#[doc = "Register `PHAOUT0BR_LFSR1INM` writer"]
pub type W = crate::W<Phaout0brLfsr1inmSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Lfsr1inmVal {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Lfsr1inmVal> for u16 {
    #[inline(always)]
    fn from(variant: Lfsr1inmVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Lfsr1inmVal {
    type Ux = u16;
}
impl crate::IsEnum for Lfsr1inmVal {}
#[doc = "Field `LFSR1INM_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Lfsr1inmValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Lfsr1inmVal>;
impl<'a, REG> Lfsr1inmValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Lfsr1inmVal::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Lfsr1inmVal::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Phaout0brVal {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Phaout0brVal> for u16 {
    #[inline(always)]
    fn from(variant: Phaout0brVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Phaout0brVal {
    type Ux = u16;
}
impl crate::IsEnum for Phaout0brVal {}
#[doc = "Field `PHAOUT0BR_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Phaout0brValR = crate::FieldReader<Phaout0brVal>;
impl Phaout0brValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Phaout0brVal> {
        match self.bits {
            65535 => Some(Phaout0brVal::Allones),
            0 => Some(Phaout0brVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Phaout0brVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Phaout0brVal::Allzeros
    }
}
impl R {
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phaout0br_val(&self) -> Phaout0brValR {
        Phaout0brValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lfsr1inm_val(&mut self) -> Lfsr1inmValW<Phaout0brLfsr1inmSpec> {
        Lfsr1inmValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`phaout0br_lfsr1inm::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`phaout0br_lfsr1inm::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Phaout0brLfsr1inmSpec;
impl crate::RegisterSpec for Phaout0brLfsr1inmSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`phaout0br_lfsr1inm::R`](R) reader structure"]
impl crate::Readable for Phaout0brLfsr1inmSpec {}
#[doc = "`write(|w| ..)` method takes [`phaout0br_lfsr1inm::W`](W) writer structure"]
impl crate::Writable for Phaout0brLfsr1inmSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PHAOUT0BR_LFSR1INM to value 0"]
impl crate::Resettable for Phaout0brLfsr1inmSpec {
    const RESET_VALUE: u32 = 0;
}
