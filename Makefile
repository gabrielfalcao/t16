T16		:= t16
T16G		:= t16g
T16P		:= t16p
INSTALL_PATH	?= $(HOME)/usr/libexec


debug release:
	cargo build $(patsubst release,--quiet,$(patsubst debug,,$@)) $(patsubst release,--release,$(patsubst debug,,$@))
	install target/$@/$(T16) $(INSTALL_PATH)/$(T16)
	install target/$@/$(T16G) $(INSTALL_PATH)/$(T16G)
	install target/$@/$(T16P) $(INSTALL_PATH)/$(T16P)
