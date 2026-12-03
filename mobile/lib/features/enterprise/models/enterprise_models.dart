class ShiftScheduleDay {
  final String date;
  final String shiftName;
  final String startTime;
  final String endTime;
  final bool isDayOff;

  const ShiftScheduleDay({
    required this.date,
    required this.shiftName,
    required this.startTime,
    required this.endTime,
    required this.isDayOff,
  });

  factory ShiftScheduleDay.fromJson(Map<String, dynamic> json) => ShiftScheduleDay(
        date: json['date'] as String,
        shiftName: json['shift_name'] as String,
        startTime: json['start_time'] as String,
        endTime: json['end_time'] as String,
        isDayOff: json['is_day_off'] as bool? ?? false,
      );
}

class ShiftSwapItem {
  final String id;
  final String requesterName;
  final String targetEmployeeName;
  final String scheduleDate;
  final String reason;
  final String status;

  const ShiftSwapItem({
    required this.id,
    required this.requesterName,
    required this.targetEmployeeName,
    required this.scheduleDate,
    required this.reason,
    required this.status,
  });

  factory ShiftSwapItem.fromJson(Map<String, dynamic> json) => ShiftSwapItem(
        id: json['id'] as String,
        requesterName: json['requester_name'] as String,
        targetEmployeeName: json['target_employee_name'] as String,
        scheduleDate: json['schedule_date'] as String,
        reason: json['reason'] as String,
        status: json['status'] as String,
      );
}

class AttendanceCorrectionItem {
  final String id;
  final String workDate;
  final String? requestedClockIn;
  final String? requestedClockOut;
  final String reason;
  final String status;
  final String? rejectionReason;

  const AttendanceCorrectionItem({
    required this.id,
    required this.workDate,
    this.requestedClockIn,
    this.requestedClockOut,
    required this.reason,
    required this.status,
    this.rejectionReason,
  });

  factory AttendanceCorrectionItem.fromJson(Map<String, dynamic> json) =>
      AttendanceCorrectionItem(
        id: json['id'] as String,
        workDate: json['work_date'] as String,
        requestedClockIn: json['requested_clock_in'] as String?,
        requestedClockOut: json['requested_clock_out'] as String?,
        reason: json['reason'] as String,
        status: json['status'] as String,
        rejectionReason: json['rejection_reason'] as String?,
      );
}

class OvertimeItem {
  final String id;
  final String workDate;
  final String startTime;
  final String endTime;
  final int durationMinutes;
  final String reason;
  final String status;

  const OvertimeItem({
    required this.id,
    required this.workDate,
    required this.startTime,
    required this.endTime,
    required this.durationMinutes,
    required this.reason,
    required this.status,
  });

  factory OvertimeItem.fromJson(Map<String, dynamic> json) => OvertimeItem(
        id: json['id'] as String,
        workDate: json['work_date'] as String,
        startTime: json['start_time'] as String,
        endTime: json['end_time'] as String,
        durationMinutes: (json['duration_minutes'] as num).toInt(),
        reason: json['reason'] as String,
        status: json['status'] as String,
      );
}

class PayslipItem {
  final String id;
  final String employeeName;
  final String employeeCode;
  final String jobTitle;
  final String departmentName;
  final String periodMonth;
  final double basicSalary;
  final double allowances;
  final double overtimePay;
  final double pph21Tax;
  final double bpjsKesehatan;
  final double bpjsKetenagakerjaan;
  final double loanDeduction;
  final double netSalary;

  const PayslipItem({
    required this.id,
    required this.employeeName,
    required this.employeeCode,
    required this.jobTitle,
    required this.departmentName,
    required this.periodMonth,
    required this.basicSalary,
    required this.allowances,
    required this.overtimePay,
    required this.pph21Tax,
    required this.bpjsKesehatan,
    required this.bpjsKetenagakerjaan,
    required this.loanDeduction,
    required this.netSalary,
  });

  factory PayslipItem.fromJson(Map<String, dynamic> json) => PayslipItem(
        id: json['id'] as String,
        employeeName: json['employee_name'] as String,
        employeeCode: json['employee_code'] as String,
        jobTitle: json['job_title'] as String,
        departmentName: json['department_name'] as String,
        periodMonth: json['period_month'] as String,
        basicSalary: (json['basic_salary'] as num).toDouble(),
        allowances: (json['allowances'] as num).toDouble(),
        overtimePay: (json['overtime_pay'] as num).toDouble(),
        pph21Tax: (json['pph21_tax'] as num).toDouble(),
        bpjsKesehatan: (json['bpjs_kesehatan'] as num).toDouble(),
        bpjsKetenagakerjaan: (json['bpjs_ketenagakerjaan'] as num).toDouble(),
        loanDeduction: (json['loan_deduction'] as num).toDouble(),
        netSalary: (json['net_salary'] as num).toDouble(),
      );
}

class ReimbursementItem {
  final String id;
  final String category;
  final String title;
  final double amount;
  final String expenseDate;
  final String? receiptUrl;
  final String status;

  const ReimbursementItem({
    required this.id,
    required this.category,
    required this.title,
    required this.amount,
    required this.expenseDate,
    this.receiptUrl,
    required this.status,
  });

  factory ReimbursementItem.fromJson(Map<String, dynamic> json) =>
      ReimbursementItem(
        id: json['id'] as String,
        category: json['category'] as String,
        title: json['title'] as String,
        amount: (json['amount'] as num).toDouble(),
        expenseDate: json['expense_date'] as String,
        receiptUrl: json['receipt_url'] as String?,
        status: json['status'] as String,
      );
}

class EmployeeLoanItem {
  final String id;
  final double amount;
  final int tenorMonths;
  final double monthlyInstallment;
  final String reason;
  final String status;

  const EmployeeLoanItem({
    required this.id,
    required this.amount,
    required this.tenorMonths,
    required this.monthlyInstallment,
    required this.reason,
    required this.status,
  });

  factory EmployeeLoanItem.fromJson(Map<String, dynamic> json) =>
      EmployeeLoanItem(
        id: json['id'] as String,
        amount: (json['amount'] as num).toDouble(),
        tenorMonths: (json['tenor_months'] as num).toInt(),
        monthlyInstallment: (json['monthly_installment'] as num).toDouble(),
        reason: json['reason'] as String,
        status: json['status'] as String,
      );
}

class ClientVisitItem {
  final String id;
  final String clientName;
  final String? clientAddress;
  final double latitude;
  final double longitude;
  final String? photoUrl;
  final String notes;
  final String outcome;
  final String visitedAt;

  const ClientVisitItem({
    required this.id,
    required this.clientName,
    this.clientAddress,
    required this.latitude,
    required this.longitude,
    this.photoUrl,
    required this.notes,
    required this.outcome,
    required this.visitedAt,
  });

  factory ClientVisitItem.fromJson(Map<String, dynamic> json) => ClientVisitItem(
        id: json['id'] as String,
        clientName: json['client_name'] as String,
        clientAddress: json['client_address'] as String?,
        latitude: (json['latitude'] as num).toDouble(),
        longitude: (json['longitude'] as num).toDouble(),
        photoUrl: json['photo_url'] as String?,
        notes: json['notes'] as String,
        outcome: json['outcome'] as String,
        visitedAt: json['visited_at'] as String,
      );
}

class KpiTargetItem {
  final String id;
  final String period;
  final String title;
  final String metricUnit;
  final double targetValue;
  final double actualValue;
  final double weightPercent;
  final String status;

  const KpiTargetItem({
    required this.id,
    required this.period,
    required this.title,
    required this.metricUnit,
    required this.targetValue,
    required this.actualValue,
    required this.weightPercent,
    required this.status,
  });

  double get progressRatio =>
      targetValue > 0 ? (actualValue / targetValue).clamp(0.0, 1.0) : 0.0;

  factory KpiTargetItem.fromJson(Map<String, dynamic> json) => KpiTargetItem(
        id: json['id'] as String,
        period: json['period'] as String,
        title: json['title'] as String,
        metricUnit: json['metric_unit'] as String,
        targetValue: (json['target_value'] as num).toDouble(),
        actualValue: (json['actual_value'] as num).toDouble(),
        weightPercent: (json['weight_percent'] as num).toDouble(),
        status: json['status'] as String,
      );
}

class AnnouncementItem {
  final String id;
  final String title;
  final String category;
  final String content;
  final bool isPinned;
  final String? authorName;
  final String publishedAt;

  const AnnouncementItem({
    required this.id,
    required this.title,
    required this.category,
    required this.content,
    required this.isPinned,
    this.authorName,
    required this.publishedAt,
  });

  factory AnnouncementItem.fromJson(Map<String, dynamic> json) =>
      AnnouncementItem(
        id: json['id'] as String,
        title: json['title'] as String,
        category: json['category'] as String,
        content: json['content'] as String,
        isPinned: json['is_pinned'] as bool? ?? false,
        authorName: json['author_name'] as String?,
        publishedAt: json['published_at'] as String,
      );
}

class UnifiedApprovalItem {
  final String id;
  final String kind;
  final String employeeName;
  final String employeeCode;
  final String title;
  final String subtitle;
  final String reason;
  final String status;

  const UnifiedApprovalItem({
    required this.id,
    required this.kind,
    required this.employeeName,
    required this.employeeCode,
    required this.title,
    required this.subtitle,
    required this.reason,
    required this.status,
  });

  factory UnifiedApprovalItem.fromJson(Map<String, dynamic> json) =>
      UnifiedApprovalItem(
        id: json['id'] as String,
        kind: json['kind'] as String,
        employeeName: json['employee_name'] as String,
        employeeCode: json['employee_code'] as String,
        title: json['title'] as String,
        subtitle: json['subtitle'] as String,
        reason: json['reason'] as String,
        status: json['status'] as String,
      );
}

class TeamMemberLiveStatus {
  final String employeeId;
  final String employeeCode;
  final String fullName;
  final String jobTitle;
  final String departmentName;
  final String liveStatus;
  final String? officeName;

  const TeamMemberLiveStatus({
    required this.employeeId,
    required this.employeeCode,
    required this.fullName,
    required this.jobTitle,
    required this.departmentName,
    required this.liveStatus,
    this.officeName,
  });

  factory TeamMemberLiveStatus.fromJson(Map<String, dynamic> json) =>
      TeamMemberLiveStatus(
        employeeId: json['employee_id'] as String,
        employeeCode: json['employee_code'] as String,
        fullName: json['full_name'] as String,
        jobTitle: json['job_title'] as String,
        departmentName: json['department_name'] as String,
        liveStatus: json['live_status'] as String,
        officeName: json['office_name'] as String?,
      );
}

class TeamMonitoringData {
  final int totalMembers;
  final int presentOnTime;
  final int late;
  final int onLeave;
  final int notClockedIn;
  final List<TeamMemberLiveStatus> members;

  const TeamMonitoringData({
    required this.totalMembers,
    required this.presentOnTime,
    required this.late,
    required this.onLeave,
    required this.notClockedIn,
    required this.members,
  });

  factory TeamMonitoringData.fromJson(Map<String, dynamic> json) =>
      TeamMonitoringData(
        totalMembers: (json['total_members'] as num).toInt(),
        presentOnTime: (json['present_on_time'] as num).toInt(),
        late: (json['late'] as num).toInt(),
        onLeave: (json['on_leave'] as num).toInt(),
        notClockedIn: (json['not_clocked_in'] as num).toInt(),
        members: (json['members'] as List<dynamic>)
            .map((e) => TeamMemberLiveStatus.fromJson(e as Map<String, dynamic>))
            .toList(),
      );
}
