<template>
  <div>
    <highchart :options="partOne" :modules="['exporting']" />
    <br>
    <highchart :options="partTwo" :modules="['exporting']" />
  </div>
</template>

<script lang="ts">
import Vue from 'vue'
import timeTicks from '@/lib/timeTicks'
import { Stars } from '@/types/stars'

function clone(o: object): object {
  return JSON.parse(JSON.stringify(o))
}

export default Vue.extend({
  props: {
    data: {
      type: Array,
      default: null,
    },
  },
  data() {
    return {
      chartTemplate: {
        title: { text: 'Time to solve part 1 from problem open' },
        tooltip: {/* fill in formatter later */ },
        yAxis: {
          title: { text: 'Time to solve' },
          type: 'logarithmic',
          tickPositions: [],
          labels: {/* fill in formatter later */ },
        },
        xAxis: { title: { text: 'Day' } },
        legend: {
          layout: 'vertical',
          align: 'right',
          verticalAlign: 'middle',
        },
        plotOptions: {
          series: {
            label: {
              connectorAllowed: false,
            },
            pointStart: 1,
          },
        },
        series: [],
        responsive: {
          rules: [{
            condition: {
              maxWidth: 500,
            },
            chartOptions: {
              legend: {
                layout: 'horizontal',
                align: 'center',
                verticalAlign: 'bottom',
              },
            },
          }],
        },
      },
    }
  },
  computed: {
    avgOne() {
      return (this as any).logAvg(true);
    },
    avgTwo() {
      return (this as any).logAvg(true);
    },
    partOne() {
      const data: any = [this.logAvg(true)];
      data.push(
        ...(this.data as Stars[]).map(s => { return { name: s.name, data: s.part1 } })
      );
      const result = (this as any).setUpChart(data);
      result.title.text = 'Time to solve part 1 from problem open'
      return result
    },
    partTwo() {
      const data: any = [this.logAvg(false)];
      data.push(
        ...(this.data as Stars[]).map(s => { return { name: s.name, data: s.part2 } })
      );
      const result = (this as any).setUpChart(data);
      result.title.text = 'Time to solve part 2 after solving part 1'
      return result
    },
  },
  methods: {
    logAvg(one: boolean) {
      const data = this.data as Stars[];
      if (data.length === 0) return [];
      const n = data[0].part1.length;
      const logSum = Array(n).fill(0);
      const cnt = Array(n).fill(0);
      for (const p of data) {
        for (let i = 0; i < n; i++) {
          const v = one ? p.part1[i] : p.part2[i];
          if (v !== null && v > 0) {
            cnt[i]++;
            logSum[i] += Math.log(v);
          }
        }
      }
      return {
        data: logSum.map((v, i) => Math.exp(v / cnt[i])),
        name: "Log avg",
        lineWidth: 5,
        color: '#fff',
      };
    },
    setUpChart(series: { name: string, data: any[] }[]): any {
      const result = clone(this.chartTemplate) as any
      result.series = series

      const allData = ([] as number[]).concat(...series.map(v => v.data)).filter(Boolean)
      result.yAxis.tickPositions = timeTicks.get(allData, Math.log10)
      result.yAxis.labels.formatter = function () { return timeTicks.format(this.value) }
      result.tooltip.formatter = function () {
        return `Day ${this.x}<br><span style="color:${this.point.color}">\u25CF</span>
                  ${this.series.name}: ${timeTicks.durationFormat(this.y)}`
      }
      return result
    },
  },
})
</script>

