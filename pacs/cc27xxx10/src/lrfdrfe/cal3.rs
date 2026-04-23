#[doc = "Register `CAL3` reader"]
pub type R = crate::R<Cal3Spec>;
#[doc = "Register `CAL3` writer"]
pub type W = crate::W<Cal3Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Dtxgain {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Dtxgain> for u16 {
    #[inline(always)]
    fn from(variant: Dtxgain) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtxgain {
    type Ux = u16;
}
impl crate::IsEnum for Dtxgain {}
#[doc = "Field `DTXGAIN` reader - Internal. Only to be used through TI provided API."]
pub type DtxgainR = crate::FieldReader<Dtxgain>;
impl DtxgainR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dtxgain> {
        match self.bits {
            65535 => Some(Dtxgain::Allones),
            0 => Some(Dtxgain::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Dtxgain::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Dtxgain::Allzeros
    }
}
#[doc = "Field `DTXGAIN` writer - Internal. Only to be used through TI provided API."]
pub type DtxgainW<'a, REG> = crate::FieldWriter<'a, REG, 16, Dtxgain>;
impl<'a, REG> DtxgainW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Dtxgain::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Dtxgain::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtxgain(&self) -> DtxgainR {
        DtxgainR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dtxgain(&mut self) -> DtxgainW<Cal3Spec> {
        DtxgainW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cal3::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cal3::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cal3Spec;
impl crate::RegisterSpec for Cal3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cal3::R`](R) reader structure"]
impl crate::Readable for Cal3Spec {}
#[doc = "`write(|w| ..)` method takes [`cal3::W`](W) writer structure"]
impl crate::Writable for Cal3Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CAL3 to value 0"]
impl crate::Resettable for Cal3Spec {
    const RESET_VALUE: u32 = 0;
}
