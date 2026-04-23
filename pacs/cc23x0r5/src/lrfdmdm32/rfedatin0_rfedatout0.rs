#[doc = "Register `RFEDATIN0_RFEDATOUT0` reader"]
pub type R = crate::R<Rfedatin0Rfedatout0Spec>;
#[doc = "Register `RFEDATIN0_RFEDATOUT0` writer"]
pub type W = crate::W<Rfedatin0Rfedatout0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Rfedatout0Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Rfedatout0Val> for u16 {
    #[inline(always)]
    fn from(variant: Rfedatout0Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Rfedatout0Val {
    type Ux = u16;
}
impl crate::IsEnum for Rfedatout0Val {}
#[doc = "Field `RFEDATOUT0_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Rfedatout0ValR = crate::FieldReader<Rfedatout0Val>;
impl Rfedatout0ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Rfedatout0Val> {
        match self.bits {
            65535 => Some(Rfedatout0Val::Allones),
            0 => Some(Rfedatout0Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Rfedatout0Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Rfedatout0Val::Allzeros
    }
}
#[doc = "Field `RFEDATOUT0_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Rfedatout0ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Rfedatout0Val>;
impl<'a, REG> Rfedatout0ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Rfedatout0Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Rfedatout0Val::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Rfedatin0Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Rfedatin0Val> for u16 {
    #[inline(always)]
    fn from(variant: Rfedatin0Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Rfedatin0Val {
    type Ux = u16;
}
impl crate::IsEnum for Rfedatin0Val {}
#[doc = "Field `RFEDATIN0_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Rfedatin0ValR = crate::FieldReader<Rfedatin0Val>;
impl Rfedatin0ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Rfedatin0Val> {
        match self.bits {
            65535 => Some(Rfedatin0Val::Allones),
            0 => Some(Rfedatin0Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Rfedatin0Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Rfedatin0Val::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfedatout0_val(&self) -> Rfedatout0ValR {
        Rfedatout0ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfedatin0_val(&self) -> Rfedatin0ValR {
        Rfedatin0ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rfedatout0_val(&mut self) -> Rfedatout0ValW<Rfedatin0Rfedatout0Spec> {
        Rfedatout0ValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfedatin0_rfedatout0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rfedatin0_rfedatout0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Rfedatin0Rfedatout0Spec;
impl crate::RegisterSpec for Rfedatin0Rfedatout0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rfedatin0_rfedatout0::R`](R) reader structure"]
impl crate::Readable for Rfedatin0Rfedatout0Spec {}
#[doc = "`write(|w| ..)` method takes [`rfedatin0_rfedatout0::W`](W) writer structure"]
impl crate::Writable for Rfedatin0Rfedatout0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets RFEDATIN0_RFEDATOUT0 to value 0"]
impl crate::Resettable for Rfedatin0Rfedatout0Spec {
    const RESET_VALUE: u32 = 0;
}
