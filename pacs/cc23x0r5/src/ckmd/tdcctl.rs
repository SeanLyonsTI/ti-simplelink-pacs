#[doc = "Register `TDCCTL` reader"]
pub type R = crate::R<TdcctlSpec>;
#[doc = "Register `TDCCTL` writer"]
pub type W = crate::W<TdcctlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cmd {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Abort = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Run = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    RunSyncStart = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    ClrResult = 0,
}
impl From<Cmd> for u8 {
    #[inline(always)]
    fn from(variant: Cmd) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cmd {
    type Ux = u8;
}
impl crate::IsEnum for Cmd {}
#[doc = "Field `CMD` reader - Internal. Only to be used through TI provided API."]
pub type CmdR = crate::FieldReader<Cmd>;
impl CmdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cmd {
        match self.bits {
            3 => Cmd::Abort,
            2 => Cmd::Run,
            1 => Cmd::RunSyncStart,
            0 => Cmd::ClrResult,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_abort(&self) -> bool {
        *self == Cmd::Abort
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_run(&self) -> bool {
        *self == Cmd::Run
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_run_sync_start(&self) -> bool {
        *self == Cmd::RunSyncStart
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clr_result(&self) -> bool {
        *self == Cmd::ClrResult
    }
}
#[doc = "Field `CMD` writer - Internal. Only to be used through TI provided API."]
pub type CmdW<'a, REG> = crate::FieldWriter<'a, REG, 2, Cmd, crate::Safe>;
impl<'a, REG> CmdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn abort(self) -> &'a mut crate::W<REG> {
        self.variant(Cmd::Abort)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn run(self) -> &'a mut crate::W<REG> {
        self.variant(Cmd::Run)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn run_sync_start(self) -> &'a mut crate::W<REG> {
        self.variant(Cmd::RunSyncStart)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clr_result(self) -> &'a mut crate::W<REG> {
        self.variant(Cmd::ClrResult)
    }
}
impl R {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cmd(&self) -> CmdR {
        CmdR::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cmd(&mut self) -> CmdW<TdcctlSpec> {
        CmdW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdcctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tdcctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TdcctlSpec;
impl crate::RegisterSpec for TdcctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tdcctl::R`](R) reader structure"]
impl crate::Readable for TdcctlSpec {}
#[doc = "`write(|w| ..)` method takes [`tdcctl::W`](W) writer structure"]
impl crate::Writable for TdcctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TDCCTL to value 0"]
impl crate::Resettable for TdcctlSpec {
    const RESET_VALUE: u32 = 0;
}
