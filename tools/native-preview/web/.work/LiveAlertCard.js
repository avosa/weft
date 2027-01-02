import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, unref as _unref, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, withCtx as _withCtx, openBlock as _openBlock, createBlock as _createBlock } from "vue";
const _hoisted_1 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-sm)", width: "100%", "max-width": "440px", "justify-content": "center" }
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-onMedia)", "--weft-line-limit": 1 }
};
const _hoisted_4 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    color: "var(--weft-color-onMediaMuted)",
    "--weft-line-limit": 1
  }
};
const _hoisted_5 = ["aria-label"];
const _hoisted_6 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-onDanger)" }
};
const _hoisted_7 = ["aria-label"];
const _hoisted_8 = ["aria-label"];
import { t } from "./i18n.ts";
const AlertShell = { name: "AlertShell", render: () => null };
const LiveRingAvatar = { name: "LiveRingAvatar", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "LiveAlertCard",
  props: {
    name: { type: String, required: true },
    photoUrl: { type: [String, null], required: false },
    title: { type: String, required: true }
  },
  emits: ["join", "mute", "dismiss"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createBlock(AlertShell, {
        class: "weft-live-alert-card",
        onTap: _cache[3] || (_cache[3] = ($event) => emit("join"))
      }, {
        default: _withCtx(() => [
          _createElementVNode("div", _hoisted_1, [
            _createVNode(LiveRingAvatar, {
              url: props.photoUrl,
              name: props.name
            }, null, 8, ["url", "name"]),
            _createElementVNode("div", _hoisted_2, [
              _createElementVNode("span", _hoisted_3, _toDisplayString(_unref(t)("live.name.is.live", { name: props.name })), 1),
              _createElementVNode("span", _hoisted_4, _toDisplayString(props.title), 1)
            ]),
            _cache[4] || (_cache[4] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
            _createElementVNode("button", {
              class: "weft-button",
              type: "button",
              onClick: _cache[0] || (_cache[0] = ($event) => emit("join")),
              style: {
                padding: "var(--weft-space-xs)",
                background: "var(--weft-color-danger)",
                "border-radius": "var(--weft-radius-md)"
              },
              "aria-label": _unref(t)("live.join")
            }, [
              _createElementVNode("span", _hoisted_6, _toDisplayString(_unref(t)("live.join")), 1)
            ], 8, _hoisted_5),
            _createElementVNode("button", {
              class: "weft-button",
              type: "button",
              onClick: _cache[1] || (_cache[1] = ($event) => emit("mute")),
              "aria-label": _unref(t)("live.mute.their.live.alerts")
            }, [
              _createVNode(Icon, {
                name: "bell-off",
                size: 13
              })
            ], 8, _hoisted_7),
            _createElementVNode("button", {
              class: "weft-button",
              type: "button",
              onClick: _cache[2] || (_cache[2] = ($event) => emit("dismiss")),
              "aria-label": _unref(t)("network.dismiss")
            }, [
              _createVNode(Icon, {
                name: "x",
                size: 13
              })
            ], 8, _hoisted_8)
          ])
        ]),
        _: 1
      });
    };
  }
});
