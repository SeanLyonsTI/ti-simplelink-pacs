#[doc = "Register `FLWS2T` reader"]
pub type R = crate::R<Flws2tSpec>;
#[doc = "Register `FLWS2T` writer"]
pub type W = crate::W<Flws2tSpec>;
#[doc = "Flash read wait states for 2T accesses\n\nValue on reset: 15"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Val {
    #[doc = "15: Wait state value 15"]
    Ws15 = 15,
    #[doc = "14: Wait state value 14"]
    Ws14 = 14,
    #[doc = "13: Wait state value 13"]
    Ws13 = 13,
    #[doc = "12: Wait state value 12"]
    Ws12 = 12,
    #[doc = "11: Wait state value 11"]
    Ws11 = 11,
    #[doc = "10: Wait state value 10"]
    Ws10 = 10,
    #[doc = "9: Wait state value 9"]
    Ws9 = 9,
    #[doc = "8: Wait state value 8"]
    Ws8 = 8,
    #[doc = "7: Wait state value 7"]
    Ws7 = 7,
    #[doc = "6: Wait state value 6"]
    Ws6 = 6,
    #[doc = "5: Wait state value 5"]
    Ws5 = 5,
    #[doc = "4: Wait state value 4"]
    Ws4 = 4,
    #[doc = "3: Wait state value 3"]
    Ws3 = 3,
    #[doc = "2: Wait state value 2"]
    Ws2 = 2,
    #[doc = "1: Wait state value 1"]
    Ws1 = 1,
    #[doc = "0: Wait state value 0"]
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
#[doc = "Field `VAL` reader - Flash read wait states for 2T accesses"]
pub type ValR = crate::FieldReader<Val>;
impl ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Val {
        match self.bits {
            15 => Val::Ws15,
            14 => Val::Ws14,
            13 => Val::Ws13,
            12 => Val::Ws12,
            11 => Val::Ws11,
            10 => Val::Ws10,
            9 => Val::Ws9,
            8 => Val::Ws8,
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
    #[doc = "Wait state value 15"]
    #[inline(always)]
    pub fn is_ws15(&self) -> bool {
        *self == Val::Ws15
    }
    #[doc = "Wait state value 14"]
    #[inline(always)]
    pub fn is_ws14(&self) -> bool {
        *self == Val::Ws14
    }
    #[doc = "Wait state value 13"]
    #[inline(always)]
    pub fn is_ws13(&self) -> bool {
        *self == Val::Ws13
    }
    #[doc = "Wait state value 12"]
    #[inline(always)]
    pub fn is_ws12(&self) -> bool {
        *self == Val::Ws12
    }
    #[doc = "Wait state value 11"]
    #[inline(always)]
    pub fn is_ws11(&self) -> bool {
        *self == Val::Ws11
    }
    #[doc = "Wait state value 10"]
    #[inline(always)]
    pub fn is_ws10(&self) -> bool {
        *self == Val::Ws10
    }
    #[doc = "Wait state value 9"]
    #[inline(always)]
    pub fn is_ws9(&self) -> bool {
        *self == Val::Ws9
    }
    #[doc = "Wait state value 8"]
    #[inline(always)]
    pub fn is_ws8(&self) -> bool {
        *self == Val::Ws8
    }
    #[doc = "Wait state value 7"]
    #[inline(always)]
    pub fn is_ws7(&self) -> bool {
        *self == Val::Ws7
    }
    #[doc = "Wait state value 6"]
    #[inline(always)]
    pub fn is_ws6(&self) -> bool {
        *self == Val::Ws6
    }
    #[doc = "Wait state value 5"]
    #[inline(always)]
    pub fn is_ws5(&self) -> bool {
        *self == Val::Ws5
    }
    #[doc = "Wait state value 4"]
    #[inline(always)]
    pub fn is_ws4(&self) -> bool {
        *self == Val::Ws4
    }
    #[doc = "Wait state value 3"]
    #[inline(always)]
    pub fn is_ws3(&self) -> bool {
        *self == Val::Ws3
    }
    #[doc = "Wait state value 2"]
    #[inline(always)]
    pub fn is_ws2(&self) -> bool {
        *self == Val::Ws2
    }
    #[doc = "Wait state value 1"]
    #[inline(always)]
    pub fn is_ws1(&self) -> bool {
        *self == Val::Ws1
    }
    #[doc = "Wait state value 0"]
    #[inline(always)]
    pub fn is_ws0(&self) -> bool {
        *self == Val::Ws0
    }
}
#[doc = "Field `VAL` writer - Flash read wait states for 2T accesses"]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 4, Val, crate::Safe>;
impl<'a, REG> ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Wait state value 15"]
    #[inline(always)]
    pub fn ws15(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws15)
    }
    #[doc = "Wait state value 14"]
    #[inline(always)]
    pub fn ws14(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws14)
    }
    #[doc = "Wait state value 13"]
    #[inline(always)]
    pub fn ws13(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws13)
    }
    #[doc = "Wait state value 12"]
    #[inline(always)]
    pub fn ws12(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws12)
    }
    #[doc = "Wait state value 11"]
    #[inline(always)]
    pub fn ws11(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws11)
    }
    #[doc = "Wait state value 10"]
    #[inline(always)]
    pub fn ws10(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws10)
    }
    #[doc = "Wait state value 9"]
    #[inline(always)]
    pub fn ws9(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws9)
    }
    #[doc = "Wait state value 8"]
    #[inline(always)]
    pub fn ws8(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws8)
    }
    #[doc = "Wait state value 7"]
    #[inline(always)]
    pub fn ws7(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws7)
    }
    #[doc = "Wait state value 6"]
    #[inline(always)]
    pub fn ws6(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws6)
    }
    #[doc = "Wait state value 5"]
    #[inline(always)]
    pub fn ws5(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws5)
    }
    #[doc = "Wait state value 4"]
    #[inline(always)]
    pub fn ws4(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws4)
    }
    #[doc = "Wait state value 3"]
    #[inline(always)]
    pub fn ws3(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws3)
    }
    #[doc = "Wait state value 2"]
    #[inline(always)]
    pub fn ws2(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws2)
    }
    #[doc = "Wait state value 1"]
    #[inline(always)]
    pub fn ws1(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws1)
    }
    #[doc = "Wait state value 0"]
    #[inline(always)]
    pub fn ws0(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ws0)
    }
}
impl R {
    #[doc = "Bits 0:3 - Flash read wait states for 2T accesses"]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - Flash read wait states for 2T accesses"]
    #[inline(always)]
    #[must_use]
    pub fn val(&mut self) -> ValW<Flws2tSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Flash Wait State 1T. This register is used to specify the number of waitstates necessary for accessing the flash in 2T mode. This register is writable only when CFG.LOCK is 1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`flws2t::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`flws2t::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Flws2tSpec;
impl crate::RegisterSpec for Flws2tSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flws2t::R`](R) reader structure"]
impl crate::Readable for Flws2tSpec {}
#[doc = "`write(|w| ..)` method takes [`flws2t::W`](W) writer structure"]
impl crate::Writable for Flws2tSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FLWS2T to value 0x0f"]
impl crate::Resettable for Flws2tSpec {
    const RESET_VALUE: u32 = 0x0f;
}
