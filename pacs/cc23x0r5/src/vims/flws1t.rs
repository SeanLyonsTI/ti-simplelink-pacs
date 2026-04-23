#[doc = "Register `FLWS1T` reader"]
pub type R = crate::R<Flws1tSpec>;
#[doc = "Register `FLWS1T` writer"]
pub type W = crate::W<Flws1tSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 7"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Val {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Ws7 = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Ws6 = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Ws5 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Ws4 = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Ws3 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Ws2 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Ws1 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Ws0 = 0,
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
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<Val>;
impl ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Val {
        match self.bits {
            7 => Val::Ws7,
            6 => Val::Ws6,
            5 => Val::Ws5,
            4 => Val::Ws4,
            3 => Val::Ws3,
            2 => Val::Ws2,
            1 => Val::Ws1,
            0 => Val::Ws0,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ws7(&self) -> bool {
        *self == Val::Ws7
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ws6(&self) -> bool {
        *self == Val::Ws6
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ws5(&self) -> bool {
        *self == Val::Ws5
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ws4(&self) -> bool {
        *self == Val::Ws4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ws3(&self) -> bool {
        *self == Val::Ws3
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ws2(&self) -> bool {
        *self == Val::Ws2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ws1(&self) -> bool {
        *self == Val::Ws1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ws0(&self) -> bool {
        *self == Val::Ws0
    }
}
#[doc = "Field `VAL` writer - Internal. Only to be used through TI provided API."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 3, Val, crate::Safe>;
impl<'a, REG> ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ws7(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws7)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ws6(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws6)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ws5(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws5)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ws4(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ws3(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws3)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ws2(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ws1(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ws0(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws0)
    }
}
impl R {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn val(&mut self) -> ValW<Flws1tSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`flws1t::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`flws1t::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Flws1tSpec;
impl crate::RegisterSpec for Flws1tSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flws1t::R`](R) reader structure"]
impl crate::Readable for Flws1tSpec {}
#[doc = "`write(|w| ..)` method takes [`flws1t::W`](W) writer structure"]
impl crate::Writable for Flws1tSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FLWS1T to value 0x07"]
impl crate::Resettable for Flws1tSpec {
    const RESET_VALUE: u32 = 0x07;
}
