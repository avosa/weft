import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, unref as _unref, createBlock as _createBlock } from "vue";
const _hoisted_1 = {
  class: "weft-app-card-body weft-vstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-sm)",
    padding: "var(--weft-space-md)",
    background: "var(--weft-color-cardIris)",
    "border-radius": "var(--weft-radius-lg)",
    border: "1px solid var(--weft-color-irisSoft)",
    width: "100%",
    "max-width": "280px"
  }
};
const _hoisted_2 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xxs)",
    padding: "var(--weft-space-xxs)",
    background: "var(--weft-color-irisSoft)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-irisDeep)", "--weft-line-limit": 1 }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-title)", color: "var(--weft-color-fg)", "--weft-line-limit": 1 }
};
const _hoisted_5 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-footnote)", color: "var(--weft-color-fgMuted)", "--weft-line-limit": 2 }
};
const _hoisted_6 = {
  key: 1,
  class: "weft-text",
  style: { font: "var(--weft-type-footnote)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_7 = {
  key: 3,
  class: "weft-text",
  style: { font: "var(--weft-type-footnote)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_8 = ["aria-label"];
const _hoisted_9 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-onAccent)" }
};
import { computed } from "vue";
import { t } from "./i18n.ts";
const PayDecline = { name: "PayDecline", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "AppCardBody",
  props: {
    label: { type: String, required: true },
    title: { type: String, required: true },
    detail: { type: [String, null], required: false },
    status: { type: [String, null], required: false },
    hasMoney: { type: Boolean, required: true },
    mine: { type: Boolean, required: true },
    actionLabel: { type: [String, null], required: false }
  },
  emits: ["pay", "decline"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    const answered = computed(() => props.status !== undefined && props.status !== "pending");
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(Icon, {
            name: props.hasMoney ? "divide" : "wallet",
            size: 13
          }, null, 8, ["name"]),
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.label), 1)
        ]),
        _createElementVNode("span", _hoisted_4, _toDisplayString(props.title), 1),
        props.detail !== undefined ? (_openBlock(), _createElementBlock("span", _hoisted_5, _toDisplayString(props.detail ?? ""), 1)) : _createCommentVNode("v-if", true),
        answered.value ? (_openBlock(), _createElementBlock("span", _hoisted_6, _toDisplayString(props.status === "declined" ? _unref(t)("calls.declined") : _unref(t)("payments.completed")), 1)) : props.hasMoney && !props.mine ? (_openBlock(), _createBlock(PayDecline, {
          key: 2,
          onPay: _cache[0] || (_cache[0] = ($event) => emit("pay")),
          onDecline: _cache[1] || (_cache[1] = ($event) => emit("decline"))
        })) : props.hasMoney ? (_openBlock(), _createElementBlock("span", _hoisted_7, _toDisplayString(_unref(t)("chat.youll.see.it.come.in")), 1)) : props.actionLabel !== undefined ? (_openBlock(), _createElementBlock("button", {
          key: 4,
          class: "weft-button",
          type: "button",
          onClick: _cache[2] || (_cache[2] = ($event) => emit("pay")),
          style: {
            width: "100%",
            padding: "var(--weft-space-sm)",
            background: "var(--weft-color-accent)",
            "border-radius": "var(--weft-radius-pill)"
          },
          "aria-label": props.actionLabel ?? ""
        }, [
          _createElementVNode("span", _hoisted_9, _toDisplayString(props.actionLabel ?? ""), 1)
        ], 8, _hoisted_8)) : _createCommentVNode("v-if", true)
      ]);
    };
  }
});
