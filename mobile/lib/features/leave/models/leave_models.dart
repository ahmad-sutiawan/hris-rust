class LeaveBalance {
  final String id;
  final String leaveTypeId;
  final String leaveTypeCode;
  final String leaveTypeName;
  final int year;
  final double allocatedDays;
  final double usedDays;
  final double remainingDays;
  final bool requiresAttachment;
  final bool isPaid;

  const LeaveBalance({
    required this.id,
    required this.leaveTypeId,
    required this.leaveTypeCode,
    required this.leaveTypeName,
    required this.year,
    required this.allocatedDays,
    required this.usedDays,
    required this.remainingDays,
    required this.requiresAttachment,
    required this.isPaid,
  });

  factory LeaveBalance.fromJson(Map<String, dynamic> json) {
    return LeaveBalance(
      id: json['id'] as String,
      leaveTypeId: json['leave_type_id'] as String,
      leaveTypeCode: json['leave_type_code'] as String,
      leaveTypeName: json['leave_type_name'] as String,
      year: (json['year'] as num).toInt(),
      allocatedDays: (json['allocated_days'] as num).toDouble(),
      usedDays: (json['used_days'] as num).toDouble(),
      remainingDays: (json['remaining_days'] as num).toDouble(),
      requiresAttachment: json['requires_attachment'] as bool? ?? false,
      isPaid: json['is_paid'] as bool? ?? true,
    );
  }
}

class LeaveRequestItem {
  final String id;
  final String employeeId;
  final String employeeName;
  final String employeeCode;
  final String employeeJobTitle;
  final String? employeeAvatarUrl;
  final String leaveTypeCode;
  final String leaveTypeName;
  final String startDate;
  final String endDate;
  final double totalDays;
  final bool isHalfDay;
  final String reason;
  final String? attachmentUrl;
  final String status;
  final String? approverName;
  final String? rejectionReason;

  const LeaveRequestItem({
    required this.id,
    required this.employeeId,
    required this.employeeName,
    required this.employeeCode,
    required this.employeeJobTitle,
    this.employeeAvatarUrl,
    required this.leaveTypeCode,
    required this.leaveTypeName,
    required this.startDate,
    required this.endDate,
    required this.totalDays,
    required this.isHalfDay,
    required this.reason,
    this.attachmentUrl,
    required this.status,
    this.approverName,
    this.rejectionReason,
  });

  factory LeaveRequestItem.fromJson(Map<String, dynamic> json) {
    return LeaveRequestItem(
      id: json['id'] as String,
      employeeId: json['employee_id'] as String,
      employeeName: json['employee_name'] as String,
      employeeCode: json['employee_code'] as String,
      employeeJobTitle: json['employee_job_title'] as String,
      employeeAvatarUrl: json['employee_avatar_url'] as String?,
      leaveTypeCode: json['leave_type_code'] as String,
      leaveTypeName: json['leave_type_name'] as String,
      startDate: json['start_date'] as String,
      endDate: json['end_date'] as String,
      totalDays: (json['total_days'] as num).toDouble(),
      isHalfDay: json['is_half_day'] as bool? ?? false,
      reason: json['reason'] as String,
      attachmentUrl: json['attachment_url'] as String?,
      status: json['status'] as String,
      approverName: json['approver_name'] as String?,
      rejectionReason: json['rejection_reason'] as String?,
    );
  }
}
