#[doc = "Register `TIMPER_TIMINC` reader"]
pub type R = crate::R<TimperTimincSpec>;
#[doc = "Register `TIMPER_TIMINC` writer"]
pub type W = crate::W<TimperTimincSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum TimincVal {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<TimincVal> for u16 {
    #[inline(always)]
    fn from(variant: TimincVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TimincVal {
    type Ux = u16;
}
impl crate::IsEnum for TimincVal {}
#[doc = "Field `TIMINC_VAL` reader - Internal. Only to be used through TI provided API."]
pub type TimincValR = crate::FieldReader<TimincVal>;
impl TimincValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TimincVal> {
        match self.bits {
            65535 => Some(TimincVal::Allones),
            0 => Some(TimincVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == TimincVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == TimincVal::Allzeros
    }
}
#[doc = "Field `TIMINC_VAL` writer - Internal. Only to be used through TI provided API."]
pub type TimincValW<'a, REG> = crate::FieldWriter<'a, REG, 16, TimincVal>;
impl<'a, REG> TimincValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(TimincVal::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(TimincVal::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum TimperVal {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<TimperVal> for u16 {
    #[inline(always)]
    fn from(variant: TimperVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TimperVal {
    type Ux = u16;
}
impl crate::IsEnum for TimperVal {}
#[doc = "Field `TIMPER_VAL` reader - Internal. Only to be used through TI provided API."]
pub type TimperValR = crate::FieldReader<TimperVal>;
impl TimperValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TimperVal> {
        match self.bits {
            65535 => Some(TimperVal::Allones),
            0 => Some(TimperVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == TimperVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == TimperVal::Allzeros
    }
}
#[doc = "Field `TIMPER_VAL` writer - Internal. Only to be used through TI provided API."]
pub type TimperValW<'a, REG> = crate::FieldWriter<'a, REG, 16, TimperVal>;
impl<'a, REG> TimperValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(TimperVal::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(TimperVal::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn timinc_val(&self) -> TimincValR {
        TimincValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn timper_val(&self) -> TimperValR {
        TimperValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timinc_val(&mut self) -> TimincValW<TimperTimincSpec> {
        TimincValW::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timper_val(&mut self) -> TimperValW<TimperTimincSpec> {
        TimperValW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timper_timinc::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`timper_timinc::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimperTimincSpec;
impl crate::RegisterSpec for TimperTimincSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timper_timinc::R`](R) reader structure"]
impl crate::Readable for TimperTimincSpec {}
#[doc = "`write(|w| ..)` method takes [`timper_timinc::W`](W) writer structure"]
impl crate::Writable for TimperTimincSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TIMPER_TIMINC to value 0"]
impl crate::Resettable for TimperTimincSpec {
    const RESET_VALUE: u32 = 0;
}
