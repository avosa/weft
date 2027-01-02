import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, createVNode as _createVNode, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-call-mini-row weft-hstack",
  style: {
    gap: "var(--weft-space-xs)",
    padding: "var(--weft-space-xs)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_2 = ["aria-label"];
const _hoisted_3 = ["aria-label"];
const _hoisted_4 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)", width: "100%", "justify-content": "center" }
};
const _hoisted_5 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-inkMuted)" }
};
const _hoisted_6 = ["aria-label"];
const _hoisted_7 = {
  class: "weft-zstack",
  style: {
    width: "38px",
    height: "38px",
    background: "var(--weft-color-coral)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
import { t } from "./i18n.ts";
import BoundedName from "./BoundedName.js";
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "CallMiniRow",
  props: {
    title: { type: String, required: true },
    status: { type: String, required: true },
    video: { type: Boolean, required: false, default: false },
    micOn: { type: Boolean, required: false, default: true }
  },
  emits: ["toggleMic", "maximize", "end"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("toggleMic")),
          "aria-label": props.micOn ? _unref(t)("chat.action.mute") : _unref(t)("chat.action.unmute")
        }, [
          _createElementVNode("div", {
            class: "weft-zstack",
            style: _normalizeStyle({
              width: "38px",
              height: "38px",
              background: props.micOn ? "var(--weft-color-inkSoft)" : "var(--weft-color-ink)",
              "border-radius": "var(--weft-radius-pill)"
            })
          }, [
            _createVNode(Icon, {
              name: props.micOn ? "mic" : "mic-off",
              size: 13
            }, null, 8, ["name"])
          ], 4)
        ], 8, _hoisted_2),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[1] || (_cache[1] = ($event) => emit("maximize")),
          style: { flex: "1 1 0%", "min-width": "0" },
          "aria-label": _unref(t)("calls.return.to.call")
        }, [
          _createElementVNode("div", _hoisted_4, [
            _createVNode(Icon, {
              name: props.video ? "video" : "phone",
              size: 13
            }, null, 8, ["name"]),
            _createVNode(BoundedName, {
              text: props.title
            }, null, 8, ["text"]),
            _createElementVNode("span", _hoisted_5, _toDisplayString(props.status), 1)
          ])
        ], 8, _hoisted_3),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[2] || (_cache[2] = ($event) => emit("end")),
          "aria-label": _unref(t)("calls.end.call")
        }, [
          _createElementVNode("div", _hoisted_7, [
            _createVNode(Icon, {
              name: "phone-down",
              size: 13
            })
          ])
        ], 8, _hoisted_6)
      ]);
    };
  }
});
