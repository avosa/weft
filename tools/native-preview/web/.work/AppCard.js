import { defineComponent as _defineComponent } from "vue";
import { openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, createVNode as _createVNode, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
import { computed } from "vue";
import AppCardBody from "./AppCardBody.js";
export default _defineComponent({
  __name: "AppCard",
  props: {
    label: { type: String, required: true },
    title: { type: String, required: true },
    detail: { type: [String, null], required: false },
    status: { type: [String, null], required: false },
    hasMoney: { type: Boolean, required: true },
    mine: { type: Boolean, required: true },
    actionLabel: { type: [String, null], required: false }
  },
  emits: ["pay", "decline", "open"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    const asksForMoney = computed(() => props.hasMoney && !props.mine && props.status === undefined);
    return (_ctx, _cache) => {
      return asksForMoney.value ? (_openBlock(), _createBlock(AppCardBody, {
        key: 0,
        class: "weft-app-card",
        label: props.label,
        title: props.title,
        detail: props.detail,
        status: props.status,
        hasMoney: props.hasMoney,
        mine: props.mine,
        actionLabel: props.actionLabel,
        onPay: _cache[0] || (_cache[0] = ($event) => emit("pay")),
        onDecline: _cache[1] || (_cache[1] = ($event) => emit("decline"))
      }, null, 8, ["label", "title", "detail", "status", "hasMoney", "mine", "actionLabel"])) : (_openBlock(), _createElementBlock("button", {
        key: 1,
        class: "weft-app-card weft-button",
        type: "button",
        onClick: _cache[4] || (_cache[4] = ($event) => emit("open")),
        "aria-label": props.title
      }, [
        _createVNode(AppCardBody, {
          label: props.label,
          title: props.title,
          detail: props.detail,
          status: props.status,
          hasMoney: props.hasMoney,
          mine: props.mine,
          actionLabel: props.actionLabel,
          onPay: _cache[2] || (_cache[2] = ($event) => emit("pay")),
          onDecline: _cache[3] || (_cache[3] = ($event) => emit("decline"))
        }, null, 8, ["label", "title", "detail", "status", "hasMoney", "mine", "actionLabel"])
      ], 8, _hoisted_1));
    };
  }
});
