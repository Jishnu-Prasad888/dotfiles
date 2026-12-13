P := /usr/share/wayland-protocols
BIN := $(HOME)/.local/bin
PROTOS := copy-capture capture-source layer-shell viewporter xdg-output xdg-shell toplevel-list
copy-capture.xml   := $(P)/staging/ext-image-copy-capture/ext-image-copy-capture-v1.xml
capture-source.xml := $(P)/staging/ext-image-capture-source/ext-image-capture-source-v1.xml
layer-shell.xml    := wlr-layer-shell-unstable-v1.xml
viewporter.xml     := $(P)/stable/viewporter/viewporter.xml
xdg-output.xml     := $(P)/unstable/xdg-output/xdg-output-unstable-v1.xml
xdg-shell.xml      := $(P)/stable/xdg-shell/xdg-shell.xml
toplevel-list.xml  := $(P)/staging/ext-foreign-toplevel-list/ext-foreign-toplevel-list-v1.xml

cursor-ring: cursor-ring.c $(PROTOS:%=%.h) $(PROTOS:%=%.c)
	$(CC) -O2 -Wall -o $@ cursor-ring.c $(PROTOS:%=%.c) $$(pkg-config --cflags --libs wayland-client cairo) -lm
$(PROTOS:%=%.h): %.h:
	wayland-scanner client-header $($*.xml) $@
$(PROTOS:%=%.c): %.c:
	wayland-scanner private-code $($*.xml) $@
install: cursor-ring
	install -Dm755 cursor-ring $(BIN)/cursor-ring
clean:
	rm -f cursor-ring $(PROTOS:%=%.h) $(PROTOS:%=%.c)
.PHONY: install clean
