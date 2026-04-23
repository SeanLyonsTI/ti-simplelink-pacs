#[doc = "Register `LFSR0BRH` reader"]
pub type R = crate::R<Lfsr0brhSpec>;
#[doc = "Register `LFSR0BRH` writer"]
pub type W = crate::W<Lfsr0brhSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 65535"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Valmsb {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Valmsb> for u16 {
    #[inline(always)]
    fn from(variant: Valmsb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Valmsb {
    type Ux = u16;
}
impl crate::IsEnum for Valmsb {}
#[doc = "Field `VALMSB` reader - Internal. Only to be used through TI provided API."]
pub type ValmsbR = crate::FieldReader<Valmsb>;
impl ValmsbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Valmsb> {
        match self.bits {
            65535 => Some(Valmsb::Allones),
            0 => Some(Valmsb::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Valmsb::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Valmsb::Allzeros
    }
}
#[doc = "Field `VALMSB` writer - Internal. Only to be used through TI provided API."]
pub type ValmsbW<'a, REG> = crate::FieldWriter<'a, REG, 16, Valmsb>;
impl<'a, REG> ValmsbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Valmsb::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Valmsb::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn valmsb(&self) -> ValmsbR {
        ValmsbR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn valmsb(&mut self) -> ValmsbW<Lfsr0brhSpec> {
        ValmsbW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfsr0brh::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr0brh::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Lfsr0brhSpec;
impl crate::RegisterSpec for Lfsr0brhSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lfsr0brh::R`](R) reader structure"]
impl crate::Readable for Lfsr0brhSpec {}
#[doc = "`write(|w| ..)` method takes [`lfsr0brh::W`](W) writer structure"]
impl crate::Writable for Lfsr0brhSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets LFSR0BRH to value 0xffff"]
impl crate::Resettable for Lfsr0brhSpec {
    const RESET_VALUE: u32 = 0xffff;
}
