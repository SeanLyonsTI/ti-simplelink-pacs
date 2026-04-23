#[doc = "Register `DIVIDENDL` writer"]
pub type W = crate::W<DividendlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Vallsb {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Vallsb> for u16 {
    #[inline(always)]
    fn from(variant: Vallsb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Vallsb {
    type Ux = u16;
}
impl crate::IsEnum for Vallsb {}
#[doc = "Field `VALLSB` writer - Internal. Only to be used through TI provided API."]
pub type VallsbW<'a, REG> = crate::FieldWriter<'a, REG, 16, Vallsb>;
impl<'a, REG> VallsbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Vallsb::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Vallsb::Allzeros)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn vallsb(&mut self) -> VallsbW<DividendlSpec> {
        VallsbW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dividendl::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DividendlSpec;
impl crate::RegisterSpec for DividendlSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`dividendl::W`](W) writer structure"]
impl crate::Writable for DividendlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DIVIDENDL to value 0"]
impl crate::Resettable for DividendlSpec {
    const RESET_VALUE: u32 = 0;
}
