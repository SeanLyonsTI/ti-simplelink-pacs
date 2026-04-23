#[doc = "Register `TXFSRP` reader"]
pub type R = crate::R<TxfsrpSpec>;
#[doc = "Register `TXFSRP` writer"]
pub type W = crate::W<TxfsrpSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Ptr {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones2 = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Ptr> for u16 {
    #[inline(always)]
    fn from(variant: Ptr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ptr {
    type Ux = u16;
}
impl crate::IsEnum for Ptr {}
#[doc = "Field `PTR` reader - Internal. Only to be used through TI provided API."]
pub type PtrR = crate::FieldReader<Ptr>;
impl PtrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ptr> {
        match self.bits {
            1023 => Some(Ptr::Allones2),
            0 => Some(Ptr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones_2(&self) -> bool {
        *self == Ptr::Allones2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Ptr::Allzeros
    }
}
#[doc = "Field `PTR` writer - Internal. Only to be used through TI provided API."]
pub type PtrW<'a, REG> = crate::FieldWriter<'a, REG, 10, Ptr>;
impl<'a, REG> PtrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones_2(self) -> &'a mut crate::W<REG> {
        self.variant(Ptr::Allones2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Ptr::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ptr(&self) -> PtrR {
        PtrR::new((self.bits & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ptr(&mut self) -> PtrW<TxfsrpSpec> {
        PtrW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfsrp::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfsrp::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TxfsrpSpec;
impl crate::RegisterSpec for TxfsrpSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`txfsrp::R`](R) reader structure"]
impl crate::Readable for TxfsrpSpec {}
#[doc = "`write(|w| ..)` method takes [`txfsrp::W`](W) writer structure"]
impl crate::Writable for TxfsrpSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TXFSRP to value 0"]
impl crate::Resettable for TxfsrpSpec {
    const RESET_VALUE: u32 = 0;
}
