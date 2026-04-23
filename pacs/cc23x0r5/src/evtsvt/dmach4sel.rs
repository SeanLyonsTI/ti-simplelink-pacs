#[doc = "Register `DMACH4SEL` reader"]
pub type R = crate::R<Dmach4selSpec>;
#[doc = "Register `DMACH4SEL` writer"]
pub type W = crate::W<Dmach4selSpec>;
#[doc = "Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "3: Selects laestrga as channel source"]
    Laestrga = 3,
    #[doc = "2: Reserved value. Should not be programmed."]
    Rsvd = 2,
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
            3 => Some(Ipid::Laestrga),
            2 => Some(Ipid::Rsvd),
            _ => None,
        }
    }
    #[doc = "Selects laestrga as channel source"]
    #[inline(always)]
    pub fn is_laestrga(&self) -> bool {
        *self == Ipid::Laestrga
    }
    #[doc = "Reserved value. Should not be programmed."]
    #[inline(always)]
    pub fn is_rsvd(&self) -> bool {
        *self == Ipid::Rsvd
    }
}
#[doc = "Field `IPID` writer - Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior."]
pub type IpidW<'a, REG> = crate::FieldWriter<'a, REG, 3, Ipid>;
impl<'a, REG> IpidW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects laestrga as channel source"]
    #[inline(always)]
    pub fn laestrga(self) -> &'a mut crate::W<REG> {
        self.variant(Ipid::Laestrga)
    }
    #[doc = "Reserved value. Should not be programmed."]
    #[inline(always)]
    pub fn rsvd(self) -> &'a mut crate::W<REG> {
        self.variant(Ipid::Rsvd)
    }
}
impl R {
    #[doc = "Bits 0:2 - Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior."]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior."]
    #[inline(always)]
    #[must_use]
    pub fn ipid(&mut self) -> IpidW<Dmach4selSpec> {
        IpidW::new(self, 0)
    }
}
#[doc = "Output Selection for DMA CH4\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dmach4sel::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dmach4sel::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach4selSpec;
impl crate::RegisterSpec for Dmach4selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach4sel::R`](R) reader structure"]
impl crate::Readable for Dmach4selSpec {}
#[doc = "`write(|w| ..)` method takes [`dmach4sel::W`](W) writer structure"]
impl crate::Writable for Dmach4selSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DMACH4SEL to value 0"]
impl crate::Resettable for Dmach4selSpec {
    const RESET_VALUE: u32 = 0;
}
