#[doc = "Register `RXFHWR` reader"]
pub type R = crate::R<RxfhwrSpec>;
#[doc = "Register `RXFHWR` writer"]
pub type W = crate::W<RxfhwrSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Data {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Data> for u16 {
    #[inline(always)]
    fn from(variant: Data) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Data {
    type Ux = u16;
}
impl crate::IsEnum for Data {}
#[doc = "Field `DATA` writer - Internal. Only to be used through TI provided API."]
pub type DataW<'a, REG> = crate::FieldWriter<'a, REG, 16, Data>;
impl<'a, REG> DataW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Data::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Data::Allzeros)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn data(&mut self) -> DataW<RxfhwrSpec> {
        DataW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfhwr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfhwr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RxfhwrSpec;
impl crate::RegisterSpec for RxfhwrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rxfhwr::R`](R) reader structure"]
impl crate::Readable for RxfhwrSpec {}
#[doc = "`write(|w| ..)` method takes [`rxfhwr::W`](W) writer structure"]
impl crate::Writable for RxfhwrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets RXFHWR to value 0"]
impl crate::Resettable for RxfhwrSpec {
    const RESET_VALUE: u32 = 0;
}
