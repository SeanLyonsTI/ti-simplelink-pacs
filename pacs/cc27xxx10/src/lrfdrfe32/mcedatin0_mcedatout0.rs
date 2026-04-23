#[doc = "Register `MCEDATIN0_MCEDATOUT0` reader"]
pub type R = crate::R<Mcedatin0Mcedatout0Spec>;
#[doc = "Register `MCEDATIN0_MCEDATOUT0` writer"]
pub type W = crate::W<Mcedatin0Mcedatout0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Mcedatout0Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Mcedatout0Val> for u16 {
    #[inline(always)]
    fn from(variant: Mcedatout0Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mcedatout0Val {
    type Ux = u16;
}
impl crate::IsEnum for Mcedatout0Val {}
#[doc = "Field `MCEDATOUT0_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Mcedatout0ValR = crate::FieldReader<Mcedatout0Val>;
impl Mcedatout0ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Mcedatout0Val> {
        match self.bits {
            65535 => Some(Mcedatout0Val::Allones),
            0 => Some(Mcedatout0Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Mcedatout0Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Mcedatout0Val::Allzeros
    }
}
#[doc = "Field `MCEDATOUT0_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Mcedatout0ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Mcedatout0Val>;
impl<'a, REG> Mcedatout0ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Mcedatout0Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Mcedatout0Val::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Mcedatin0Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Mcedatin0Val> for u16 {
    #[inline(always)]
    fn from(variant: Mcedatin0Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mcedatin0Val {
    type Ux = u16;
}
impl crate::IsEnum for Mcedatin0Val {}
#[doc = "Field `MCEDATIN0_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Mcedatin0ValR = crate::FieldReader<Mcedatin0Val>;
impl Mcedatin0ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Mcedatin0Val> {
        match self.bits {
            65535 => Some(Mcedatin0Val::Allones),
            0 => Some(Mcedatin0Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Mcedatin0Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Mcedatin0Val::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mcedatout0_val(&self) -> Mcedatout0ValR {
        Mcedatout0ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mcedatin0_val(&self) -> Mcedatin0ValR {
        Mcedatin0ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mcedatout0_val(&mut self) -> Mcedatout0ValW<Mcedatin0Mcedatout0Spec> {
        Mcedatout0ValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcedatin0_mcedatout0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcedatin0_mcedatout0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Mcedatin0Mcedatout0Spec;
impl crate::RegisterSpec for Mcedatin0Mcedatout0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcedatin0_mcedatout0::R`](R) reader structure"]
impl crate::Readable for Mcedatin0Mcedatout0Spec {}
#[doc = "`write(|w| ..)` method takes [`mcedatin0_mcedatout0::W`](W) writer structure"]
impl crate::Writable for Mcedatin0Mcedatout0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCEDATIN0_MCEDATOUT0 to value 0"]
impl crate::Resettable for Mcedatin0Mcedatout0Spec {
    const RESET_VALUE: u32 = 0;
}
