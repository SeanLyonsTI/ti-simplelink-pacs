#[doc = "Register `PBEDATIN0_PBEDATOUT0` reader"]
pub type R = crate::R<Pbedatin0Pbedatout0Spec>;
#[doc = "Register `PBEDATIN0_PBEDATOUT0` writer"]
pub type W = crate::W<Pbedatin0Pbedatout0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Pbedatout0Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Pbedatout0Val> for u16 {
    #[inline(always)]
    fn from(variant: Pbedatout0Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pbedatout0Val {
    type Ux = u16;
}
impl crate::IsEnum for Pbedatout0Val {}
#[doc = "Field `PBEDATOUT0_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Pbedatout0ValR = crate::FieldReader<Pbedatout0Val>;
impl Pbedatout0ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pbedatout0Val> {
        match self.bits {
            65535 => Some(Pbedatout0Val::Allones),
            0 => Some(Pbedatout0Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Pbedatout0Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Pbedatout0Val::Allzeros
    }
}
#[doc = "Field `PBEDATOUT0_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Pbedatout0ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Pbedatout0Val>;
impl<'a, REG> Pbedatout0ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Pbedatout0Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Pbedatout0Val::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Pbedatin0Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Pbedatin0Val> for u16 {
    #[inline(always)]
    fn from(variant: Pbedatin0Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pbedatin0Val {
    type Ux = u16;
}
impl crate::IsEnum for Pbedatin0Val {}
#[doc = "Field `PBEDATIN0_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Pbedatin0ValR = crate::FieldReader<Pbedatin0Val>;
impl Pbedatin0ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pbedatin0Val> {
        match self.bits {
            65535 => Some(Pbedatin0Val::Allones),
            0 => Some(Pbedatin0Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Pbedatin0Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Pbedatin0Val::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbedatout0_val(&self) -> Pbedatout0ValR {
        Pbedatout0ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbedatin0_val(&self) -> Pbedatin0ValR {
        Pbedatin0ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbedatout0_val(&mut self) -> Pbedatout0ValW<Pbedatin0Pbedatout0Spec> {
        Pbedatout0ValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pbedatin0_pbedatout0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pbedatin0_pbedatout0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pbedatin0Pbedatout0Spec;
impl crate::RegisterSpec for Pbedatin0Pbedatout0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pbedatin0_pbedatout0::R`](R) reader structure"]
impl crate::Readable for Pbedatin0Pbedatout0Spec {}
#[doc = "`write(|w| ..)` method takes [`pbedatin0_pbedatout0::W`](W) writer structure"]
impl crate::Writable for Pbedatin0Pbedatout0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PBEDATIN0_PBEDATOUT0 to value 0"]
impl crate::Resettable for Pbedatin0Pbedatout0Spec {
    const RESET_VALUE: u32 = 0;
}
