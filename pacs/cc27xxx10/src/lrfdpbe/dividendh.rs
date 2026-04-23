#[doc = "Register `DIVIDENDH` writer"]
pub type W = crate::W<DividendhSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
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
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn valmsb(&mut self) -> ValmsbW<DividendhSpec> {
        ValmsbW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dividendh::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DividendhSpec;
impl crate::RegisterSpec for DividendhSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`dividendh::W`](W) writer structure"]
impl crate::Writable for DividendhSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DIVIDENDH to value 0"]
impl crate::Resettable for DividendhSpec {
    const RESET_VALUE: u32 = 0;
}
