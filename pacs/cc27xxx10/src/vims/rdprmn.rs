#[doc = "Register `RDPRMN` reader"]
pub type R = crate::R<RdprmnSpec>;
#[doc = "Register `RDPRMN` writer"]
pub type W = crate::W<RdprmnSpec>;
#[doc = "Protection configuration value. Undefined values will read protect whole protectable region\n\nValue on reset: 15"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Val {
    #[doc = "15: Protection is Disabled"]
    Prot0kb = 15,
    #[doc = "14: Protect First 2KB"]
    Prot2kb = 14,
    #[doc = "13: Protect First 4KB"]
    Prot4kb = 13,
    #[doc = "12: Protect First 6KB"]
    Prot6kb = 12,
    #[doc = "11: Protect First 8KB"]
    Prot8kb = 11,
    #[doc = "10: Protect First 10KB"]
    Prot10kb = 10,
    #[doc = "9: Protect First 12KB"]
    Prot12kb = 9,
    #[doc = "8: Protect First 14KB"]
    Prot14kb = 8,
    #[doc = "7: Protect First 16KB"]
    Prot16kb = 7,
}
impl From<Val> for u8 {
    #[inline(always)]
    fn from(variant: Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Val {
    type Ux = u8;
}
impl crate::IsEnum for Val {}
#[doc = "Field `VAL` reader - Protection configuration value. Undefined values will read protect whole protectable region"]
pub type ValR = crate::FieldReader<Val>;
impl ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Val> {
        match self.bits {
            15 => Some(Val::Prot0kb),
            14 => Some(Val::Prot2kb),
            13 => Some(Val::Prot4kb),
            12 => Some(Val::Prot6kb),
            11 => Some(Val::Prot8kb),
            10 => Some(Val::Prot10kb),
            9 => Some(Val::Prot12kb),
            8 => Some(Val::Prot14kb),
            7 => Some(Val::Prot16kb),
            _ => None,
        }
    }
    #[doc = "Protection is Disabled"]
    #[inline(always)]
    pub fn is_prot_0kb(&self) -> bool {
        *self == Val::Prot0kb
    }
    #[doc = "Protect First 2KB"]
    #[inline(always)]
    pub fn is_prot_2kb(&self) -> bool {
        *self == Val::Prot2kb
    }
    #[doc = "Protect First 4KB"]
    #[inline(always)]
    pub fn is_prot_4kb(&self) -> bool {
        *self == Val::Prot4kb
    }
    #[doc = "Protect First 6KB"]
    #[inline(always)]
    pub fn is_prot_6kb(&self) -> bool {
        *self == Val::Prot6kb
    }
    #[doc = "Protect First 8KB"]
    #[inline(always)]
    pub fn is_prot_8kb(&self) -> bool {
        *self == Val::Prot8kb
    }
    #[doc = "Protect First 10KB"]
    #[inline(always)]
    pub fn is_prot_10kb(&self) -> bool {
        *self == Val::Prot10kb
    }
    #[doc = "Protect First 12KB"]
    #[inline(always)]
    pub fn is_prot_12kb(&self) -> bool {
        *self == Val::Prot12kb
    }
    #[doc = "Protect First 14KB"]
    #[inline(always)]
    pub fn is_prot_14kb(&self) -> bool {
        *self == Val::Prot14kb
    }
    #[doc = "Protect First 16KB"]
    #[inline(always)]
    pub fn is_prot_16kb(&self) -> bool {
        *self == Val::Prot16kb
    }
}
#[doc = "Field `VAL` writer - Protection configuration value. Undefined values will read protect whole protectable region"]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 4, Val>;
impl<'a, REG> ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Protection is Disabled"]
    #[inline(always)]
    pub fn prot_0kb(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Prot0kb)
    }
    #[doc = "Protect First 2KB"]
    #[inline(always)]
    pub fn prot_2kb(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Prot2kb)
    }
    #[doc = "Protect First 4KB"]
    #[inline(always)]
    pub fn prot_4kb(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Prot4kb)
    }
    #[doc = "Protect First 6KB"]
    #[inline(always)]
    pub fn prot_6kb(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Prot6kb)
    }
    #[doc = "Protect First 8KB"]
    #[inline(always)]
    pub fn prot_8kb(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Prot8kb)
    }
    #[doc = "Protect First 10KB"]
    #[inline(always)]
    pub fn prot_10kb(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Prot10kb)
    }
    #[doc = "Protect First 12KB"]
    #[inline(always)]
    pub fn prot_12kb(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Prot12kb)
    }
    #[doc = "Protect First 14KB"]
    #[inline(always)]
    pub fn prot_14kb(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Prot14kb)
    }
    #[doc = "Protect First 16KB"]
    #[inline(always)]
    pub fn prot_16kb(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Prot16kb)
    }
}
impl R {
    #[doc = "Bits 0:3 - Protection configuration value. Undefined values will read protect whole protectable region"]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - Protection configuration value. Undefined values will read protect whole protectable region"]
    #[inline(always)]
    #[must_use]
    pub fn val(&mut self) -> ValW<RdprmnSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Read Protect Main. First 16KB of flash main region can be protected with granularity of 2KB. This register is sticky 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rdprmn::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rdprmn::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdprmnSpec;
impl crate::RegisterSpec for RdprmnSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rdprmn::R`](R) reader structure"]
impl crate::Readable for RdprmnSpec {}
#[doc = "`write(|w| ..)` method takes [`rdprmn::W`](W) writer structure"]
impl crate::Writable for RdprmnSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets RDPRMN to value 0x0f"]
impl crate::Resettable for RdprmnSpec {
    const RESET_VALUE: u32 = 0x0f;
}
