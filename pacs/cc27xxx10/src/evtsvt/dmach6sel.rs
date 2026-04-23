#[doc = "Register `DMACH6SEL` reader"]
pub type R = crate::R<Dmach6selSpec>;
#[doc = "Register `DMACH6SEL` writer"]
pub type W = crate::W<Dmach6selSpec>;
#[doc = "Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "10: Selects spi1txtrg as channel source"]
    Spi1txtrg = 10,
    #[doc = "8: Selects cantrga as channel source"]
    Cantrga = 8,
}
impl From<Ipid> for u8 {
    #[inline(always)]
    fn from(variant: Ipid) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ipid {
    type Ux = u8;
}
impl crate::IsEnum for Ipid {}
#[doc = "Field `IPID` reader - Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior."]
pub type IpidR = crate::FieldReader<Ipid>;
impl IpidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ipid> {
        match self.bits {
            10 => Some(Ipid::Spi1txtrg),
            8 => Some(Ipid::Cantrga),
            _ => None,
        }
    }
    #[doc = "Selects spi1txtrg as channel source"]
    #[inline(always)]
    pub fn is_spi1txtrg(&self) -> bool {
        *self == Ipid::Spi1txtrg
    }
    #[doc = "Selects cantrga as channel source"]
    #[inline(always)]
    pub fn is_cantrga(&self) -> bool {
        *self == Ipid::Cantrga
    }
}
#[doc = "Field `IPID` writer - Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior."]
pub type IpidW<'a, REG> = crate::FieldWriter<'a, REG, 4, Ipid>;
impl<'a, REG> IpidW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects spi1txtrg as channel source"]
    #[inline(always)]
    pub fn spi1txtrg(self) -> &'a mut crate::W<REG> {
        self.variant(Ipid::Spi1txtrg)
    }
    #[doc = "Selects cantrga as channel source"]
    #[inline(always)]
    pub fn cantrga(self) -> &'a mut crate::W<REG> {
        self.variant(Ipid::Cantrga)
    }
}
impl R {
    #[doc = "Bits 0:3 - Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior."]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior."]
    #[inline(always)]
    #[must_use]
    pub fn ipid(&mut self) -> IpidW<Dmach6selSpec> {
        IpidW::new(self, 0)
    }
}
#[doc = "Output Selection for DMA CH6\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dmach6sel::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dmach6sel::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach6selSpec;
impl crate::RegisterSpec for Dmach6selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach6sel::R`](R) reader structure"]
impl crate::Readable for Dmach6selSpec {}
#[doc = "`write(|w| ..)` method takes [`dmach6sel::W`](W) writer structure"]
impl crate::Writable for Dmach6selSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DMACH6SEL to value 0"]
impl crate::Resettable for Dmach6selSpec {
    const RESET_VALUE: u32 = 0;
}
